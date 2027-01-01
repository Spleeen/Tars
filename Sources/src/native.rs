// Tars - Fenêtres, ressources et intégration au shell - 01/01/2027 - Nicolas Richard
use crate::{wide,model::*,install};
use windows_sys::Win32::{Foundation::*,Graphics::{Dwm::*,Gdi::*},System::{LibraryLoader::GetModuleHandleW,Memory::*,DataExchange::*},
    UI::{Shell::*,HiDpi::*,Controls::*,WindowsAndMessaging::*,Input::KeyboardAndMouse::*}};
use std::{mem::size_of,ptr::{null,null_mut}};
pub const NOTIFY:u32=WM_APP+10;
pub const OPTIONS:u32=WM_APP+11;
pub const SHOW:u32=WM_APP+12;
pub const SETTINGS:&str="NR.Tars.31.Settings";
pub const PANEL:&str="NR.Tars.31.Menu";
pub fn instance()->HINSTANCE{unsafe{GetModuleHandleW(null())}}
pub fn error(p:&Prefs,fr:&str,en:&str){unsafe{
    MessageBoxW(null_mut(),wide(p.t(fr,en)).as_ptr(),wide("Tars").as_ptr(),MB_OK|MB_ICONERROR);
}}
pub fn register(class:&str,proc:WNDPROC,flags:u32)->bool{unsafe{
    let name=wide(class);
    let c=WNDCLASSEXW{cbSize:size_of::<WNDCLASSEXW>()as u32,lpfnWndProc:proc,style:flags,hInstance:instance(),lpszClassName:name.as_ptr(),hCursor:LoadCursorW(null_mut(),IDC_ARROW),..Default::default()};
    RegisterClassExW(&c)!=0||GetLastError()==ERROR_CLASS_ALREADY_EXISTS
}}
pub fn plain_outline(hwnd:HWND){unsafe{
    DwmSetWindowAttribute(hwnd,34,(&0xfffffffeu32 as *const u32).cast(),4);
    DwmSetWindowAttribute(hwnd,33,(&1u32 as *const u32).cast(),4);
}}
pub fn frame(hwnd:HWND,dark:bool,small:bool){unsafe{
    let corner=if small{3u32}else{2u32};
    let mode=dark as i32;
    DwmSetWindowAttribute(hwnd,20,(&mode as *const i32).cast(),4);
    DwmSetWindowAttribute(hwnd,33,(&corner as *const u32).cast(),4);
}}
pub fn icon(n:i32)->HICON{unsafe{
    let mut handle=null_mut();
    let resource=1usize as *const u16;
    if LoadIconWithScaleDown(instance(),resource,n,n,&mut handle)<0{
        handle=LoadImageW(instance(),resource,IMAGE_ICON,n,n,LR_DEFAULTCOLOR);
    }
    handle
}}
pub fn set_icons(hwnd:HWND,dpi:u32,clean:bool){unsafe{
    for(k,metric)in [(ICON_BIG,SM_CXICON),(ICON_SMALL,SM_CXSMICON)]{
        let ico=if clean{null_mut()}else{icon(GetSystemMetricsForDpi(metric,dpi))};
        let old=SendMessageW(hwnd,WM_SETICON,k as usize,ico as isize)as HICON;
        if !old.is_null()&&old!=ico{DestroyIcon(old);}
    }
}}
// A status check never posts a notification. Respect Windows and per-app policy.
#[derive(Debug,PartialEq,Eq)]
pub enum ToastState{Ready,Disabled,FirstUse}
pub fn toast(message:Option<&str>)->windows::core::Result<ToastState>{
    use windows::{core::HSTRING,Data::Xml::Dom::XmlDocument,UI::Notifications::{ToastNotification,ToastNotificationManager,NotificationSetting}};
    let notifier=ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(APP_ID))?;
    // A new sender may have no notification record until its first Show.
    // Send through Windows only. It applies the user's notification and focus settings.
    match notifier.Setting(){
        Ok(NotificationSetting::Enabled)=>{},
        Ok(_)=>return Ok(ToastState::Disabled),
        Err(e) if e.code().0 as u32==0x80070490=>{
            if message.is_none(){return Ok(ToastState::FirstUse);}
        }
        Err(e)=>return Err(e)
    }
    if let Some(message)=message{
        let body=message.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;");
        let doc=XmlDocument::new()?;
        doc.LoadXml(&HSTRING::from(format!(r#"<toast><visual><binding template="ToastGeneric"><text>Tars</text><text>{body}</text></binding></visual></toast>"#)))?;
        notifier.Show(&ToastNotification::CreateToastNotification(&doc)?)?;
    }
    Ok(ToastState::Ready)
}
pub fn notification(hwnd:HWND,p:&Prefs,operation:u32,message:Option<(&str,&str)>)->bool{unsafe{
    let mut n=NOTIFYICONDATAW{cbSize:size_of::<NOTIFYICONDATAW>()as u32,hWnd:hwnd,uID:1,uCallbackMessage:NOTIFY,..Default::default()};
    let copy=|dest:&mut[u16],s:&str|{let max=dest.len()-1;for(a,b)in dest.iter_mut().take(max).zip(s.encode_utf16()){*a=b;}};
    if let Some((title,body))=message{
        n.uFlags=NIF_INFO;n.dwInfoFlags=NIIF_INFO|NIIF_RESPECT_QUIET_TIME;
        copy(&mut n.szInfoTitle,title);copy(&mut n.szInfo,body);
    }else if operation!=NIM_DELETE{
        n.uFlags=NIF_ICON|NIF_TIP|NIF_MESSAGE;
        n.hIcon=icon(GetSystemMetricsForDpi(SM_CXSMICON,GetDpiForWindow(hwnd).max(96)));
        copy(&mut n.szTip,p.t("Tars - Ouvrir les indicateurs","Tars - Open indicators"));
    }
    let ok=Shell_NotifyIconW(operation,&n)!=0;
    if !n.hIcon.is_null(){DestroyIcon(n.hIcon);}
    ok
}}
pub fn open(hwnd:HWND,name:&str){
    if name.is_empty(){return}
    unsafe{ShellExecuteW(hwnd,wide("open").as_ptr(),wide(name).as_ptr(),null(),null(),SW_SHOWNORMAL);}
}
pub fn tasks(hwnd:HWND){
    if let Some(sys)=install::folder(&FOLDERID_System){open(hwnd,&sys.join("Taskmgr.exe").to_string_lossy());}
}
pub fn copy_ip(hwnd:HWND,addr:&str)->bool{
    if addr.parse::<std::net::IpAddr>().is_err(){return false;}
    unsafe{
        let buf=wide(addr);let n=buf.len()*2;
        let mem=GlobalAlloc(GMEM_MOVEABLE,n);
        if mem.is_null(){return false;}
        let dst=GlobalLock(mem);
        if dst.is_null(){GlobalFree(mem);return false;}
        std::ptr::copy_nonoverlapping(buf.as_ptr(),dst.cast(),buf.len());GlobalUnlock(mem);
        if OpenClipboard(hwnd)==0{GlobalFree(mem);return false;}
        let ok=EmptyClipboard()!=0&&!SetClipboardData(13,mem).is_null();
        CloseClipboard();if !ok{GlobalFree(mem);}
        ok
    }
}
pub fn xy(param:isize)->POINT{POINT{x:(param as i16)as i32,y:((param>>16)as i16)as i32}}
pub fn watch(h:HWND){unsafe{
    let mut tr=TRACKMOUSEEVENT{cbSize:size_of::<TRACKMOUSEEVENT>()as u32,dwFlags:TME_LEAVE,hwndTrack:h,dwHoverTime:0};
    TrackMouseEvent(&mut tr);
}}
pub fn pointer()->POINT{unsafe{let mut p=POINT::default();GetCursorPos(&mut p);p}}
pub fn key(v:u16)->bool{unsafe{GetKeyState(v as i32)<0}}
pub fn redraw(h:HWND){unsafe{if !h.is_null(){InvalidateRect(h,null(),0);}}}
pub fn theme(h:HWND,dark:bool){unsafe{SetWindowTheme(h,wide(if dark{"DarkMode_Explorer"}else{"Explorer"}).as_ptr(),null());}}
pub fn text(h:HWND)->String{unsafe{
    let size=GetWindowTextLengthW(h);if size<=0||size>4096{return String::new();}
    let mut buf=vec![0u16;size as usize+1];
    let actual=GetWindowTextW(h,buf.as_mut_ptr(),size+1);
    String::from_utf16_lossy(&buf[..actual.max(0)as usize])
}}
pub fn ctrl(hwnd:HWND,id:i32)->HWND{unsafe{GetDlgItem(hwnd,id)}}
pub fn code(w:usize)->i32{(w&0xffff)as i32}
pub fn client(hwnd:HWND)->RECT{unsafe{let mut r=RECT::default();GetClientRect(hwnd,&mut r);r}}
pub fn cursor(hand:bool){unsafe{SetCursor(LoadCursorW(null_mut(),if hand{IDC_HAND}else{IDC_ARROW}));}}
pub fn wheel(w:usize)->i32{((w>>16)as i16)as i32}
pub fn dpi(hwnd:HWND)->u32{unsafe{GetDpiForWindow(hwnd).max(96)}}
pub fn dispatch(msg:&MSG){unsafe{TranslateMessage(msg);DispatchMessageW(msg);}}
pub fn common(){unsafe{
    let init=INITCOMMONCONTROLSEX{dwSize:size_of::<INITCOMMONCONTROLSEX>()as u32,dwICC:ICC_STANDARD_CLASSES|ICC_LISTVIEW_CLASSES|ICC_WIN95_CLASSES|ICC_LINK_CLASS};
    InitCommonControlsEx(&init);
}}
#[derive(Default)]
pub struct Tooltip{window:HWND,owner:HWND,label:Vec<u16>,area:RECT}
impl Tooltip{
    pub fn hide(&mut self){
        if !self.window.is_null(){unsafe{
            SendMessageW(self.window,TTM_POP,0,0);
            let tool=TTTOOLINFOW{cbSize:size_of::<TTTOOLINFOW>()as u32,hwnd:self.owner,uId:1,..Default::default()};
            SendMessageW(self.window,TTM_DELTOOLW,0,&tool as *const _ as isize);
        }}
        self.label.clear();
    }
    pub fn set(&mut self,owner:HWND,area:RECT,label:&str,dark:bool){
        if label.is_empty(){self.hide();return;}
        unsafe{
            if self.window.is_null(){
                self.owner=owner;
                self.window=CreateWindowExW(WS_EX_TOPMOST|WS_EX_NOACTIVATE,TOOLTIPS_CLASSW,null(),WS_POPUP|TTS_ALWAYSTIP|TTS_NOPREFIX,0,0,0,0,owner,null_mut(),instance(),null());
                if self.window.is_null(){return;}
                SendMessageW(self.window,TTM_SETDELAYTIME,TTDT_INITIAL as usize,400);
                theme(self.window,dark);
            }
            if self.area.left==area.left&&self.area.top==area.top&&self.label==wide(label){return;}
            self.hide();self.area=area;self.label=wide(label);
            let tool=TTTOOLINFOW{cbSize:size_of::<TTTOOLINFOW>()as u32,uFlags:TTF_SUBCLASS,hwnd:owner,uId:1,rect:area,lpszText:self.label.as_mut_ptr(),..Default::default()};
            SendMessageW(self.window,TTM_ADDTOOLW,0,&tool as *const _ as isize);
        }
    }
}
impl Drop for Tooltip{fn drop(&mut self){unsafe{
    if !self.window.is_null()&&IsWindow(self.window)!=0{DestroyWindow(self.window);}
}}}
