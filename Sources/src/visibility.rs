// Tars - Maintien des indicateurs devant la barre Windows - 01/01/2027 - Nicolas Richard
use crate::strip::{bounds,Slot};
use windows_sys::Win32::{Foundation::*,UI::WindowsAndMessaging::*};

// Explorer slides its window off the monitor. Keep the last complete
// horizontal layout and project only the visible rows onto this monitor.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Slice{pub top:i32,pub source:i32,pub height:i32}
fn project(slot:Slot,shell:RECT,screen:RECT,dpi:u32)->Option<Slice>{
    if slot.dpi!=dpi||slot.width()==0||slot.left<shell.left||
       slot.right>shell.right||slot.height()!=shell.bottom-shell.top||
       slot.left<screen.left||slot.right>screen.right{return None;}
    let top=shell.top.max(screen.top);
    let height=shell.bottom.min(screen.bottom)-top;
    // Leave the activation edge entirely to Explorer.
    (height>crate::draw::px(2,dpi)).then_some(Slice{
        top,source:top-shell.top,height
    })
}
pub fn view(slot:Slot,task:HWND)->Option<Slice>{unsafe{
    if task.is_null()||IsWindowVisible(task)==0||cloaked(task){return None;}
    let shell=bounds(task);
    let mut rc=crate::strip::monitor(task).rcMonitor;
    if let Some(clip)=region(task){
        rc.top=rc.top.max(shell.top.saturating_add(clip.top));
        rc.bottom=rc.bottom.min(shell.top.saturating_add(clip.bottom));
    }
    project(slot,shell,rc,
        windows_sys::Win32::UI::HiDpi::GetDpiForWindow(task).max(96))
}}
pub fn auto_hide()->bool{unsafe{
    use windows_sys::Win32::UI::Shell::*;
    let mut data=APPBARDATA{cbSize:std::mem::size_of::<APPBARDATA>()as u32,
        ..Default::default()};
    SHAppBarMessage(ABM_GETSTATE,&mut data)as u32 & ABS_AUTOHIDE!=0
}}

// A Shell click may raise the taskbar without moving it. Z-order work is only
// warranted when Explorer itself covers a hit-testable pixel of our strip.
pub fn covered_by(bar:HWND,task:HWND)->bool{unsafe{
    if bar.is_null()||task.is_null()||IsWindowVisible(bar)==0||IsWindowVisible(task)==0{return false;}
    let r=bounds(bar);
    if r.right<=r.left||r.bottom<=r.top{return false;}
    let p=POINT{x:r.left+(r.right-r.left)/2,y:r.top+(r.bottom-r.top)/2};
    let above=WindowFromPoint(p);
    if above!=task&&(above.is_null()||above==bar||IsChild(task,above)==0){return false;}
    // WindowFromPoint can see Explorer through a zero-alpha pixel even
    // when the strip is already above it. Confirm the actual stacking.
    let mut at=bar;
    for _ in 0..128{
        at=GetWindow(at,GW_HWNDPREV);
        if at==task{return true;}
        if at.is_null()||at==bar{break;}
    }
    false
}}
pub fn restore(bar:HWND,task:HWND)->bool{
    if !covered_by(bar,task){return false;}
    unsafe{SetWindowPos(bar,HWND_TOPMOST,0,0,0,0,
        SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE|SWP_NOOWNERZORDER)!=0}
}

// A transient accessibility error must not replace a known-good layout.
// A genuinely full taskbar, another monitor or a new DPI invalidates it.
pub fn valid_previous(slot:Slot,shell:RECT,dpi:u32)->bool{
    slot.width()>0&&slot.height()>0&&slot.dpi==dpi&&
    slot.left>=shell.left&&slot.right<=shell.right&&
    slot.top==shell.top&&slot.bottom==shell.bottom
}
pub fn keep_previous(slot:Slot,task:HWND)->bool{unsafe{
    !task.is_null()&&IsWindowVisible(task)!=0&&
        valid_previous(slot,bounds(task),windows_sys::Win32::UI::HiDpi::GetDpiForWindow(task).max(96))
}}
// Ignore two contradictory layout samples while Explorer animates buttons.
// If there is truly no space, yield it to the taskbar on the third sample.
pub fn defer_empty(slot:Slot,attempt:u8)->bool{
    slot.width()==0&&(slot==Slot::default()||attempt<=2)
}
pub fn defer_fullscreen(hidden:bool,candidate:bool,confirmed:bool)->bool{
    candidate&&!hidden&&!confirmed
}
pub fn retry(attempt:u8)->Option<u32>{
    [90,250,650,1600].get(attempt as usize).copied()
}
pub fn cloaked(task:HWND)->bool{unsafe{
    use windows_sys::Win32::Graphics::Dwm::*;
    let mut flag=0u32;
    DwmGetWindowAttribute(task,DWMWA_CLOAKED as u32,(&mut flag as *mut u32).cast(),4)>=0&&flag!=0
}}
fn region(task:HWND)->Option<RECT>{unsafe{
    use windows_sys::Win32::Graphics::Gdi::*;
    let r=CreateRectRgn(0,0,0,0);
    if r.is_null(){return None;}
    let mut rc=RECT::default();
    let ok=GetWindowRgn(task,r)!=0&&GetRgnBox(r,&mut rc)!=0;
    DeleteObject(r);ok.then_some(rc)
}}
// Read-only real desktop check. No titles, screenshots, addresses or input.
pub fn track_test()->bool{unsafe{
    let start=std::time::Instant::now();let mut last=String::new();
    let task=crate::strip::tray();let bar=crate::install::find();
    if task.is_null()||bar.is_null(){return false;}
    let mut state=false;let mut next=0;
    while start.elapsed().as_secs()<16{
        let now=start.elapsed().as_millis();
        if now>=next{state=auto_hide();next=now+400;}
        let a=bounds(task);let b=bounds(bar);
        let msg=format!("auto={state} shell={}:{} visible={} cloak={} region={:?} bar={}:{} visible={}",
            a.top,a.bottom,IsWindowVisible(task)!=0,cloaked(task),region(task).map(|r|(r.top,r.bottom)),b.top,b.bottom,IsWindowVisible(bar)!=0);
        if msg!=last{crate::checks::report(&format!("{now} {msg}"));last=msg;}
        std::thread::sleep(std::time::Duration::from_millis(9));
    }
    true
}}
// Exercise a real compositor without manipulating Explorer or user input.
pub fn stack_test()->bool{unsafe{
    use std::{ptr::null_mut,time::Instant};
    struct Window(HWND);
    impl Drop for Window{fn drop(&mut self){unsafe{if !self.0.is_null(){DestroyWindow(self.0);}}}}
    let class="NR.Tars.TestStack";
    if !crate::native::register(class,Some(DefWindowProcW),0){return false;}
    let make=||Window(CreateWindowExW(WS_EX_LAYERED|WS_EX_TOPMOST|WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW,
        crate::wide(class).as_ptr(),std::ptr::null(),WS_POPUP,40,40,16,16,
        null_mut(),null_mut(),crate::native::instance(),std::ptr::null()));
    let active=GetForegroundWindow();
    let bar=make();let shell=make();
    for h in [bar.0,shell.0]{
        if h.is_null()||SetLayeredWindowAttributes(h,0,1,LWA_ALPHA)==0{return false;}
        ShowWindow(h,SW_SHOWNOACTIVATE);
    }
    let mut times=[0u128;100];let mut cycles=0;
    for _ in 0..12{
        ShowWindow(shell.0,SW_SHOWMINNOACTIVE);
        if IsIconic(shell.0)==0||GetForegroundWindow()!=active{return false;}
        ShowWindow(shell.0,SW_SHOWNOACTIVATE);
        if IsIconic(shell.0)!=0||GetForegroundWindow()!=active||!windows_sys::Win32::UI::Input::KeyboardAndMouse::GetCapture().is_null(){return false;}
        cycles+=1;
    }
    crate::checks::report(&format!("minimize_restore={cycles} capture=false"));
    for time in &mut times{
        if SetWindowPos(shell.0,HWND_TOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE)==0||
            !covered_by(bar.0,shell.0){crate::checks::report("occlusion not detected");return false;}
        let start=Instant::now();
        if !restore(bar.0,shell.0){return false;}
        *time=start.elapsed().as_micros();
        if WindowFromPoint(POINT{x:48,y:48})!=bar.0||restore(bar.0,shell.0){
            crate::checks::report("stack not restored");return false;
        }
    }
    let focus=GetForegroundWindow()==active;
    times.sort_unstable();
    crate::checks::report(&format!("stack=100/100 focus_preserved={focus} median_us={} max_us={}",times[50],times[99]));
    focus
}}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn auto_hide_tracks_each_row_without_crossing_the_monitor(){
        for dpi in [96,120,144,192]{
            let height=crate::draw::px(48,dpi);
            let screen=RECT{left:-1920,top:-120,right:0,bottom:960};
            for bottom in [false,true]{
                let base=if bottom{screen.bottom-height}else{screen.top};
                let slot=Slot{left:-1400,right:-200,top:base,bottom:base+height,dpi};
                for delta in (0..=height).chain((0..height).rev()){
                    let y=if bottom{base+delta}else{base-delta};
                    let shell=RECT{top:y,bottom:y+height,..screen};
                    let actual=project(slot,shell,screen,dpi);
                    if height-delta<=crate::draw::px(2,dpi){
                        assert!(actual.is_none());continue;
                    }
                    let crop=actual.unwrap();
                    assert_eq!(crop.top-crop.source,y);
                    assert_eq!(crop.height,height-delta);
                    assert!(crop.top>=screen.top&&crop.top+crop.height<=screen.bottom);
                    assert!(project(slot,shell,screen,dpi+24).is_none());
                    assert!(project(slot,RECT{right:-500,..shell},screen,dpi).is_none());
                }
            }
        }
    }
    #[test]fn stationary_window_follows_dwm_cloaking(){unsafe{
        use windows_sys::Win32::Graphics::Dwm::*;
        use std::ptr::{null,null_mut};
        if std::env::var_os("TARS_TEST_COMPOSITOR").is_none(){return;}
        struct TestWindow(HWND);
        impl Drop for TestWindow{fn drop(&mut self){unsafe{DestroyWindow(self.0);}}}
        let win=TestWindow(CreateWindowExW(WS_EX_LAYERED|WS_EX_NOACTIVATE|WS_EX_TRANSPARENT|WS_EX_TOOLWINDOW,
            crate::wide("STATIC").as_ptr(),null(),WS_POPUP,40,40,160,40,null_mut(),null_mut(),crate::native::instance(),null()));
        assert!(!win.0.is_null());
        assert_ne!(SetLayeredWindowAttributes(win.0,0,0,LWA_ALPHA),0);
        ShowWindow(win.0,SW_SHOWNOACTIVATE);
        let b=bounds(win.0);
        let slot=Slot{left:b.left,right:b.right,top:b.top,bottom:b.bottom,dpi:crate::native::dpi(win.0)};
        for _ in 0..20{
            for flag in [1u32,0]{
                assert!(DwmSetWindowAttribute(win.0,DWMWA_CLOAK as u32,(&flag as *const u32).cast(),4)>=0);
                DwmFlush();
                assert_ne!(IsWindowVisible(win.0),0);
                assert_eq!(bounds(win.0).top,b.top);
                assert_eq!(view(slot,win.0).is_none(),flag!=0);
            }
        }
        println!("DWM hide/reveal 20/20");
    }}
    #[test]fn no_flicker_on_transient_shell_failure(){
        let slot=Slot{left:858,right:1699,top:1040,bottom:1080,dpi:96};
        let screen=RECT{left:0,right:1920,top:1040,bottom:1080};
        assert!(valid_previous(slot,screen,96));
        assert!(!valid_previous(slot,screen,120));
        assert!(!valid_previous(slot,RECT{top:0,bottom:40,..screen},96));
        assert!(!valid_previous(slot,RECT{right:1366,..screen},96));
        assert!(!valid_previous(Slot::default(),screen,96));
        assert_eq!(retry(4),None);
        assert!(defer_fullscreen(false,true,false));
        assert!(!defer_fullscreen(false,false,false));
        assert!(!defer_fullscreen(false,true,true));
        assert!(!defer_fullscreen(true,true,false));
        let full=Slot{right:slot.left,..slot};
        assert!(defer_empty(full,1)&&defer_empty(full,2));
        assert!(!defer_empty(full,3));
        assert!(!defer_empty(slot,1));
        assert!(defer_empty(Slot::default(),4));
    }
}
