// Tars - Entrée Windows - 01/01/2027 - Nicolas Richard
#![windows_subsystem="windows"]
mod model;
mod gpu;
mod driver;
mod desktop;
mod sampler;
mod native;
mod settings;
mod install;
mod graphs;
mod checks;
mod panel;
mod online;
mod strip;
mod visibility;
mod telemetry;
mod draw;
fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain([0]).collect()}
fn main(){
    let args:Vec<_>=std::env::args().collect();
    if args.get(1).is_some_and(|s|s=="--sensor"){driver::serve();return;}
    unsafe{windows_sys::Win32::System::Com::CoInitializeEx(std::ptr::null_mut(),2);}
    unsafe{let _=windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(windows::core::PCWSTR(wide(model::APP_ID).as_ptr()));}
    use windows_sys::Win32::Networking::WinSock::*;
    let mut wsa=WSADATA::default();
    let sockets=unsafe{WSAStartup(0x0202,&mut wsa)}==0;
    native::common();
    let ok=match args.get(1).map(|s|s.as_str()){
        Some("--probe")=>checks::probe(),
        Some("--bench")=>checks::benchmark(),
        Some("--gpu")=>checks::system_gpu(),
        Some("--test-tiles")=>desktop::test_tiles(),
        Some("--test-open")=>settings::check_open(),
        Some("--stack-test")=>visibility::stack_test(),
        Some("--notification-status")=>match native::toast(None){Ok(enabled)=>{checks::report(&format!("notifications={enabled:?}"));true},Err(e)=>{checks::report(&format!("{e}"));false}},
        Some("--status")=>checks::status(),
        Some("--selftest")=>checks::selftest(),
        Some("--preview")=>checks::preview(&args),
        _=>desktop::run(&args),
    };
    draw::release();
    if sockets{unsafe{WSACleanup();}}
    unsafe{windows_sys::Win32::System::Com::CoUninitialize();}
    if !ok{std::process::exit(1);}
}
