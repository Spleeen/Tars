// Tars - Installation par utilisateur et retour arrière - 01/01/2027 - Nicolas Richard
use crate::{model::*,wide};
use std::{env,fs,io,os::windows::{fs::MetadataExt,process::CommandExt},path::{Path,PathBuf},process::Command,ptr::{null,null_mut}};
use windows::{core::{Interface,PCWSTR},Win32::{System::Com::{CoCreateInstance,IPersistFile,STGM_READ,CLSCTX_INPROC_SERVER},UI::Shell::{IShellLinkW,ShellLink}}};
use windows_sys::Win32::{Foundation::*,System::{Com::CoTaskMemFree,Registry::*,Threading::*},Storage::FileSystem::*,UI::{Shell::*,WindowsAndMessaging::*}};
pub const CLASS:&str="NR.Tars.31.Bar";
const UNINSTALL:&str=r"Software\Microsoft\Windows\CurrentVersion\Uninstall\NicolasRichard.Tars";
pub fn current()->PathBuf{env::current_exe().unwrap_or_default()}
pub fn same(left:&Path,right:&Path)->bool{left.as_os_str().eq_ignore_ascii_case(right.as_os_str())}
pub fn installed()->bool{same(&current(),&install_path())}
pub fn find()->HWND{unsafe{FindWindowW(wide(CLASS).as_ptr(),null())}}
pub fn folder(id:&windows_sys::core::GUID)->Option<PathBuf>{unsafe{
    let mut name=null_mut();
    if SHGetKnownFolderPath(id,0,null_mut(),&mut name)<0||name.is_null(){return None;}
    let path=PathBuf::from(PCWSTR(name).to_string().unwrap_or_default());
    CoTaskMemFree(name.cast());path.is_absolute().then_some(path)
}}
pub fn version_field(path:&Path,key:&str)->String{unsafe{
    let file=wide(&path.to_string_lossy());let n=GetFileVersionInfoSizeW(file.as_ptr(),null_mut());
    if n==0||n>0x100000{return String::new();}
    let mut data=vec![0u8;n as usize];
    if GetFileVersionInfoW(file.as_ptr(),0,n,data.as_mut_ptr().cast())==0{return String::new();}
    let query=wide(&format!(r"\StringFileInfo\040904b0\{key}"));
    let mut content=null_mut();let mut size=0;
    if VerQueryValueW(data.as_ptr().cast(),query.as_ptr(),&mut content,&mut size)==0||content.is_null()||size==0{return String::new();}
    String::from_utf16_lossy(std::slice::from_raw_parts(content.cast::<u16>(),size as usize-1))
}}
fn safe(path:&Path,dir:bool)->bool{
    fs::symlink_metadata(path).is_ok_and(|m|m.file_attributes()&0x400==0&&if dir{m.is_dir()}else{m.is_file()})
}
fn valid(path:&Path)->bool{
    safe(path,false)&&version_field(path,"ProductName")=="Tars"&&version_field(path,"CompanyName")=="Nicolas Richard"
}
fn target(path:&Path)->Option<PathBuf>{unsafe{
    if !safe(path,false){return None;}
    let link:IShellLinkW=CoCreateInstance(&ShellLink,None,CLSCTX_INPROC_SERVER).ok()?;
    let persist:IPersistFile=link.cast().ok()?;
    persist.Load(PCWSTR(wide(&path.to_string_lossy()).as_ptr()),STGM_READ).ok()?;
    let mut data=[0u16;32768];
    link.GetPath(&mut data,null_mut(),4).ok()?;
    Some(PathBuf::from(crate::telemetry::string(&data)))
}}
fn link_path(start:bool)->Option<PathBuf>{folder(if start{&FOLDERID_Startup}else{&FOLDERID_Programs}).map(|dir|dir.join("Tars.lnk"))}
fn own_link(start:bool)->bool{
    link_path(start).and_then(|path|target(&path)).is_some_and(|p|same(&p,&install_path()))
}
pub fn startup()->bool{own_link(true)}
pub fn shortcut(start:bool,on:bool)->bool{
    let Some(path)=link_path(start)else{return false;};
    if path.exists(){
        if !own_link(start){return false;}
        if !on{return fs::remove_file(path).is_ok();}
        if start{return true;}
    }
    if !on{return true;}
    let exe=install_path();
    if !valid(&exe){return false;}
    let result=(||->windows::core::Result<()>{unsafe{
        let link:IShellLinkW=CoCreateInstance(&ShellLink,None,CLSCTX_INPROC_SERVER)?;
        let persist:IPersistFile=link.cast()?;
        let name=wide(&exe.to_string_lossy());let name=PCWSTR(name.as_ptr());
        link.SetPath(name)?;link.SetIconLocation(name,0)?;
        let props:windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore=link.cast()?;
        let val=windows::Win32::System::Com::StructuredStorage::PROPVARIANT::from(APP_ID);
        props.SetValue(&windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID,&val)?;
        props.Commit()?;
        link.SetWorkingDirectory(PCWSTR(wide(&exe.parent().unwrap().to_string_lossy()).as_ptr()))?;
        persist.Save(PCWSTR(wide(&path.to_string_lossy()).as_ptr()),true)
    }})();
    result.is_ok()&&own_link(start)
}
fn registration(on:bool)->bool{unsafe{
    let key=wide(UNINSTALL);
    if !on{return matches!(RegDeleteKeyW(HKEY_CURRENT_USER,key.as_ptr()),ERROR_SUCCESS|ERROR_FILE_NOT_FOUND);}
    let write=|field:&str,value:&str|{
        let v=wide(value);
        RegSetKeyValueW(HKEY_CURRENT_USER,key.as_ptr(),wide(field).as_ptr(),REG_SZ,v.as_ptr().cast(),v.len()as u32*2)==0
    };
    let path=install_path();let name=path.to_string_lossy();let version=version_field(&path,"ProductVersion");
    write("DisplayName","Tars")&&write("DisplayVersion",&version)&&write("Publisher","Nicolas Richard")&&
    write("DisplayIcon",&format!("{name},0"))&&write("InstallLocation",&path.parent().unwrap().to_string_lossy())&&
    write("UninstallString",&format!("\"{name}\" --uninstall"))
}}
pub fn stop()->bool{unsafe{
    let window=find();if window.is_null(){return true;}
    let mut pid=0;GetWindowThreadProcessId(window,&mut pid);
    let handle=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION|PROCESS_SYNCHRONIZE,0,pid);
    if handle.is_null(){return false;}
    let mut name=[0u16;32768];let mut len=name.len()as u32;
    let ok=QueryFullProcessImageNameW(handle,0,name.as_mut_ptr(),&mut len)!=0&&
        same(Path::new(&String::from_utf16_lossy(&name[..len as usize])),&install_path())&&
        PostMessageW(window,WM_CLOSE,0,0)!=0&&WaitForSingleObject(handle,15000)==WAIT_OBJECT_0;
    CloseHandle(handle);ok
}}
fn start()->bool{
    let Ok(mut child)=Command::new(install_path()).arg("--installed").spawn()else{return false;};
    for _ in 0..120{
        if child.try_wait().ok().flatten().is_some(){return false;}
        if !find().is_null(){return true;}
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    false
}
fn copy_executable(source:&Path,dest:&Path)->io::Result<()>{
    let mut input=fs::File::open(source)?;
    let mut out=fs::OpenOptions::new().create_new(true).write(true).open(dest)?;
    let count=io::copy(&mut input,&mut out)?;
    if count!=input.metadata()?.len(){return Err(io::ErrorKind::InvalidData.into());}
    out.sync_all()
}
// A scheduled upgrade may only replace an already installed instance under
// the lock screen. Never dismiss an open settings window or an active drag.
fn can_upgrade()->bool{unsafe{
    use windows_sys::Win32::System::RemoteDesktop::*;
    let h=find();
    if h.is_null()||
        !FindWindowW(wide(crate::native::SETTINGS).as_ptr(),null()).is_null()||
        IsWindowVisible(FindWindowW(wide(crate::native::PANEL).as_ptr(),null()))!=0{
        return false;
    }
    let mut bits=0usize;
    if SendMessageTimeoutW(h,crate::desktop::HEALTH,0,0,SMTO_ABORTIFHUNG,500,&mut bits)==0
        ||bits&(8192|16384)!=0{return false;}
    let mut buf=null_mut();let mut size=0;
    if WTSQuerySessionInformationW(null_mut(),WTS_CURRENT_SESSION,
        WTSSessionInfoEx,&mut buf,&mut size)==0||buf.is_null(){return false;}
    let locked=if size as usize>=std::mem::size_of::<WTSINFOEXW>(){
        let info=&*buf.cast::<WTSINFOEXW>();
        info.Level==1&&info.Data.WTSInfoExLevel1.SessionId!=0&&
            info.Data.WTSInfoExLevel1.SessionState==WTSActive&&
            info.Data.WTSInfoExLevel1.SessionFlags==WTS_SESSIONSTATE_LOCK as i32
    }else{false};
    WTSFreeMemory(buf.cast());
    locked
}}
pub fn deploy(locked_only:bool)->bool{
    let app=install_path();let dir=app.parent().unwrap();
    let previous=dir.join("Tars.previous.exe");let source=current();
    if !app.is_absolute()||same(&source,&app)||!valid(&source)||version_field(&source,"ProductVersion")!=VERSION{return false;}
    if fs::create_dir_all(dir).is_err()||!safe(dir,true){return false;}
    let exists=app.exists();let login=startup();let menu=own_link(false);
    if exists&&!valid(&app){return false;}
    if locked_only&&(!exists||version_field(&app,"ProductVersion")!="3.2.0.1"||!can_upgrade()){return false;}
    for s in [true,false]{if link_path(s).is_none_or(|path|path.exists()&&!own_link(s)){return false;}}
    if exists&&fs::read(&source).ok().is_some_and(|data|fs::read(&app).is_ok_and(|old|data==old)){
        return shortcut(false,true)&&registration(true)&&(!find().is_null()||start());
    }
    if previous.exists()&&!valid(&previous){return false;}
    if locked_only&&!can_upgrade(){return false;}
    if !stop(){return false;}
    if exists{
        if previous.exists()&&fs::remove_file(&previous).is_err(){start();return false;}
        if fs::rename(&app,&previous).is_err(){start();return false;}
    }
    let deployed=copy_executable(&source,&app).is_ok()&&valid(&app)&&version_field(&app,"ProductVersion")==VERSION&&
        shortcut(false,true)&&shortcut(true,login||!exists)&&registration(true)&&start();
    if !deployed{
        stop();shortcut(false,menu);shortcut(true,login);
        if safe(&app,false){let _=fs::remove_file(&app);}
        if exists&&fs::rename(&previous,&app).is_ok(){registration(true);start();}
        else{registration(false);}
    }
    deployed
}
pub fn rollback()->bool{
    let path=install_path();let prev=path.with_file_name("Tars.previous.exe");
    if installed()||!safe(path.parent().unwrap(),true)||!valid(&path)||!valid(&prev)||!stop(){return false;}
    let backup=path.with_file_name(format!("Tars {}.exe",VERSION));
    if backup.exists()||fs::rename(&path,&backup).is_err(){start();return false;}
    if fs::rename(&prev,&path).is_err(){let _=fs::rename(&backup,&path);start();return false;}
    let _=fs::rename(backup,prev);
    registration(true)&&start()
}
// Windows locks the running image. An external installer can remove it directly.
// The installed image uses Windows PowerShell only for this final installation step.
pub fn uninstall(p:&Prefs)->bool{
    let path=install_path();
    if !valid(&path)||!safe(path.parent().unwrap(),true){return false;}
    let q=wide(p.t("Désinstaller Tars et conserver les réglages ?","Uninstall Tars and keep your settings?"));
    if unsafe{MessageBoxW(null_mut(),q.as_ptr(),wide("Tars").as_ptr(),MB_OKCANCEL|MB_ICONQUESTION|MB_DEFBUTTON2)}!=IDOK{return true;}
    if !stop()||!shortcut(true,false)||!shortcut(false,false){return false;}
    let prev=path.with_file_name("Tars.previous.exe");
    if valid(&prev)&&fs::remove_file(prev).is_err(){return false;}
    if installed(){
        let Some(sys)=folder(&FOLDERID_System)else{return false;};
        let ps=sys.join(r"WindowsPowerShell\v1.0\powershell.exe");
        let body=r#"$ErrorActionPreference='Stop'
Wait-Process -Id ([int]$env:Tars_PARENT) -Timeout 15 -ErrorAction SilentlyContinue
$root=Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'Programs\Tars'
$file=Join-Path $root 'Tars.exe'
if((Get-Item -LiteralPath $root).Attributes.HasFlag([IO.FileAttributes]::ReparsePoint)){exit 1}
$item=Get-Item -LiteralPath $file
if($item.VersionInfo.ProductName -ne 'Tars' -or $item.VersionInfo.CompanyName -ne 'Nicolas Richard' -or $item.Attributes.HasFlag([IO.FileAttributes]::ReparsePoint)){exit 1}
Remove-Item -LiteralPath $file
if(!(Get-ChildItem -LiteralPath $root -Force)){[IO.Directory]::Delete($root,$false)}"#;
        if Command::new(ps).args(["-NoLogo","-NoProfile","-NonInteractive","-WindowStyle","Hidden","-Command",body])
            .env("Tars_PARENT",std::process::id().to_string()).creation_flags(CREATE_NO_WINDOW).spawn().is_err(){return false;}
    }else{
        if fs::remove_file(&path).is_err(){return false;}
        let _=fs::remove_dir(path.parent().unwrap());
    }
    registration(false)
}
