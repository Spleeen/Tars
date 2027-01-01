// Tars - Boucle graphique, ordre des fenêtres et reprise de la barre - 01/01/2027 - Nicolas Richard
use crate::{model::*,draw::*,strip::{self,Layout,Drag,Slot},graphs::{self,Gesture},online::*,telemetry::tick,panel::*,native::*,settings,install,sampler::*,wide};
use std::{cell::RefCell,ptr::{null,null_mut}};
use windows_sys::Win32::{Foundation::*,Graphics::Gdi::*,UI::{WindowsAndMessaging::*,Input::KeyboardAndMouse::*,Accessibility::{SetWinEventHook,UnhookWinEvent,HWINEVENTHOOK},Shell::{NIM_ADD,NIM_MODIFY,NIM_DELETE}},System::{Threading::*,RemoteDesktop::*}};
const CLOCK_TICK:usize=1;
const ARRANGE:usize=2;
const QUICK:usize=3;
const COPIED:usize=4;
const REBUILD:usize=5;
const SNAP:usize=6;
const CHECK_DRAG:usize=7;
const CONFIRM_FULLSCREEN:usize=10;
const TRACK:usize=11;
const RESTACK:u32=WM_APP+20;
thread_local!{static QUEUED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
unsafe fn request_stack(bar:HWND){
    QUEUED.with(|q|{if !q.replace(true)&&PostMessageW(bar,RESTACK,0,0)==0{q.set(false);}});
}
const RETRY_SLOT:usize=8;
const RETRY_FRAME:usize=9;
const FOREGROUND:u32=WM_APP+6;
const OPEN:u32=WM_APP+7;
const HIDE:u32=WM_APP+8;
pub const HEALTH:u32=WM_APP+19;
const RIGHT_CLICK:u32=WM_APP+9;


const MOUSE_LEAVE:u32=0x2a3;
#[derive(Default)]
struct Hooks{shell:HWND,cloak:HWINEVENTHOOK,foreground:HWINEVENTHOOK,change:HWINEVENTHOOK,reorder:HWINEVENTHOOK,capture:HWINEVENTHOOK}
impl Hooks{
    fn connect(&mut self){unsafe{
        let flags=WINEVENT_OUTOFCONTEXT|WINEVENT_SKIPOWNPROCESS;
        if self.foreground.is_null(){
            self.foreground=SetWinEventHook(EVENT_SYSTEM_FOREGROUND,EVENT_SYSTEM_FOREGROUND,null_mut(),Some(event),0,0,flags);
        }
        let tray=strip::tray();
        if tray==self.shell&&!tray.is_null(){return;}
        self.shell=tray;
        for handle in [&mut self.cloak,&mut self.change,&mut self.reorder,&mut self.capture]{
            if !handle.is_null(){UnhookWinEvent(*handle);*handle=null_mut();}
        }
        if tray.is_null(){return;}
        let mut pid=0;GetWindowThreadProcessId(tray,&mut pid);
        if pid!=0{
            self.cloak=SetWinEventHook(EVENT_OBJECT_CLOAKED,EVENT_OBJECT_UNCLOAKED,null_mut(),Some(event),pid,0,flags);
            self.change=SetWinEventHook(EVENT_OBJECT_LOCATIONCHANGE,EVENT_OBJECT_LOCATIONCHANGE,null_mut(),Some(event),pid,0,flags);
            self.capture=SetWinEventHook(EVENT_SYSTEM_CAPTURESTART,EVENT_SYSTEM_CAPTUREEND,null_mut(),Some(event),pid,0,flags);
            self.reorder=SetWinEventHook(EVENT_OBJECT_SHOW,EVENT_OBJECT_FOCUS,null_mut(),Some(event),pid,0,flags);
        }
    }}
}
impl Drop for Hooks{fn drop(&mut self){for h in [self.foreground,self.cloak,self.change,self.reorder,self.capture]{if !h.is_null(){unsafe{UnhookWinEvent(h);}}}}}
unsafe extern "system" fn event(_:HWINEVENTHOOK,e:u32,h:HWND,_:i32,_:i32,_:u32,_:u32){
    let (bar,task)=access(|a|(a.bar,a.hooks.shell));if bar.is_null(){return;}
    if e==EVENT_SYSTEM_FOREGROUND{PostMessageW(bar,FOREGROUND,0,0);}
    else if !task.is_null()&&(task==h||IsChild(task,h)!=0){
        // StartAllBack can cloak the taskbar without moving or hiding its HWND.
        // Query the live compositor state, even if a hide and reveal were coalesced.
        if task==h&&matches!(e,EVENT_OBJECT_CLOAKED|EVENT_OBJECT_UNCLOAKED|EVENT_OBJECT_LOCATIONCHANGE|EVENT_OBJECT_HIDE|EVENT_OBJECT_SHOW){
            access(|a|a.follow());
            timer(bar,TRACK,16);
        }
        // Handle Explorer's capture in this event turn, before the next compositor frame.
        // Later reorder notifications remain coalesced and never change focus.
        if matches!(e,EVENT_SYSTEM_CAPTURESTART|EVENT_SYSTEM_CAPTUREEND){access(|a|a.keep_visible());}
        request_stack(bar);
        if matches!(e,EVENT_OBJECT_LOCATIONCHANGE|EVENT_OBJECT_SHOW|EVENT_OBJECT_HIDE){
            timer(bar,ARRANGE,120);
        }
    }
}
struct App{
    bar:HWND,popup:HWND,outline:Option<(i32,i32,i32,bool,u8,u32)>,gear:HWND,gear_tip:Tooltip,button_pos:(i32,i32,i32),layout:Layout,hooks:Hooks,gesture:Gesture,drag:Option<Drag>,force_move:bool,
    tooltip:Tooltip,action_tip:Tooltip,canvas:Option<Surface>,page:Option<Surface>,style:Theme,palette:Theme,
    menu:usize,focus:Interaction,hits:Vec<Hit>,plots:Vec<(i32,i32)>,max_scroll:i32,anchor:POINT,prefs:Prefs,frame:Frame,history:History,
    online:Online,generation:u64,ranking:Ranking,worker:Worker,alarms:Alarms,taskbar:u32,
    crop:Option<crate::visibility::Slice>,auto_hide:bool,
    hidden:bool,locked:bool,rate:u32,last_search:u64,arrange_due:bool,retries:u8,frame_retries:u8,
}
thread_local!{static APP:RefCell<Option<App>>=const{RefCell::new(None)};}
fn access<T:Default>(f:impl FnOnce(&mut App)->T)->T{
    APP.with(|s|s.try_borrow_mut().ok().and_then(|mut d|d.as_mut().map(f)).unwrap_or_default())
}
fn send(h:HWND,msg:u32,w:usize,l:isize){unsafe{if !h.is_null(){PostMessageW(h,msg,w,l);}}}
fn timer(h:HWND,id:usize,ms:u32){unsafe{KillTimer(h,id);SetTimer(h,id,ms,None);}}
fn stop_timer(h:HWND,id:usize){unsafe{KillTimer(h,id);}}
fn show(hwnd:HWND,on:bool){unsafe{
    if on!=(IsWindowVisible(hwnd)!=0){ShowWindow(hwnd,if on{SW_SHOWNOACTIVATE}else{SW_HIDE});}
}}
fn surface(s:&mut Option<Surface>,w:i32,h:i32,dpi:u32,transparent:bool)->Option<&Surface>{
    if s.as_ref().is_none_or(|v|v.resized(w,h,dpi)){
        *s=Surface::new(w,h,dpi,transparent).ok();
        if let Some(view)=s.as_ref(){view.cache_text(true);}
    }
    s.as_ref()
}
fn action_at(hits:&[Hit],x:f32,y:f32)->Action{
    hits.iter().rev().find(|hit|hit.contains(x,y)).map(|hit|hit.action).unwrap_or_default()
}
// Sample a single, icon-free strip of the visible shell at panel opening.
// Discard the bitmap immediately. No pixel capture during the sampling loop.
fn taskbar_tint(shell:HWND,bar:HWND)->Option<u32>{unsafe{
    if shell.is_null()||bar.is_null()||IsWindowVisible(shell)==0{return None;}
    let rect=strip::bounds(bar);let bounds=strip::bounds(shell);
    let w=(rect.right-rect.left).min(160);
    let x=rect.left+(rect.right-rect.left-w)/2;
    let y=rect.top+2;
    if w<20||y<bounds.top||y>=bounds.bottom||x<bounds.left||x+w>bounds.right{return None;}
    let hit=WindowFromPoint(POINT{x:x+w/2,y});
    if hit!=bar&&GetAncestor(hit,GA_ROOT)!=shell{return None;}
    let screen=GetDC(null_mut());if screen.is_null(){return None;}
    let dc=CreateCompatibleDC(screen);let image=CreateCompatibleBitmap(screen,w,1);
    let mut samples=vec![];
    if !dc.is_null()&&!image.is_null(){
        let old=SelectObject(dc,image);
        if BitBlt(dc,0,0,w,1,screen,x,y,SRCCOPY)!=0{
            for i in (0..w).step_by(5){let v=GetPixel(dc,i,0);if v!=0xffffffff{samples.push(rgb(v));}}
        }
        SelectObject(dc,old);
    }
    if !image.is_null(){DeleteObject(image);}
    if !dc.is_null(){DeleteDC(dc);}
    ReleaseDC(null_mut(),screen);
    samples.sort_by_key(|&c|brightness(c));
    samples.get(samples.len()/2).copied()
}}
fn brightness(c:u32)->u32{((c>>16)*21+((c>>8)&255)*72+(c&255)*7)/100}
impl App{
    fn match_bar(&mut self){
        if self.prefs[Appearance]!=3||self.palette.high{return;}
        let Some(tint)=taskbar_tint(self.hooks.shell,self.bar)else{return};
        let dark=brightness(tint)<135;
        let mut c=Theme::new(&self.prefs,dark);
        self.style=c;
        let level=brightness(tint);
        let shade=if dark{if level>55{50}else{8}}else if level<211{64}else{10};
        c.bg=mix(tint,c.bg,shade);
        c.card=mix(c.bg,c.ink,if dark{5}else{3});
        c.line=mix(c.bg,c.ink,17);c.track=mix(c.bg,c.ink,24);
        c.muted=mix(c.ink,c.bg,24);
        self.palette=c;
    }
    fn new(bar:HWND,popup:HWND,p:Prefs)->Option<Self>{
        let worker=Worker::new(bar)?;
        let taskbar=unsafe{RegisterWindowMessageW(wide("TaskbarCreated").as_ptr())};
        let mut hooks=Hooks::default();hooks.connect();
        Some(Self{bar,popup,outline:None,gear:make_gear(popup,&p),gear_tip:Tooltip::default(),button_pos:(0,0,0),worker,hooks,taskbar,layout:Layout::default(),gesture:Gesture::default(),drag:None,force_move:false,
            tooltip:Tooltip::default(),action_tip:Tooltip::default(),canvas:None,page:None,style:Theme::new(&p,system_dark(false)),palette:Theme::new(&p,p.dark(true)),
            menu:COUNT,focus:Interaction::default(),hits:Vec::new(),plots:Vec::new(),max_scroll:0,anchor:POINT::default(),prefs:p,frame:Frame::default(),history:History::new(),
            online:Online::default(),generation:0,ranking:Ranking::default(),alarms:Alarms::default(),crop:None,auto_hide:false,hidden:strip::fullscreen(),locked:false,
            rate:0,last_search:0,arrange_due:false,retries:0,frame_retries:0,})
    }
    fn boot(&mut self){
        unsafe{WTSRegisterSessionNotification(self.bar,NOTIFY_FOR_THIS_SESSION);}
        notification(self.bar,&self.prefs,NIM_ADD,None);
        self.tracking();self.reflow();self.sample(true,true);self.schedule();
    }
    fn reflow(&mut self){
        if self.locked{return;}
        if self.drag.is_some(){self.arrange_due=true;return;}
        self.arrange_due=false;self.last_search=tick();self.worker.arrange();
    }
    fn tracking(&mut self){
        stop_timer(self.bar,TRACK);
        self.auto_hide=!self.locked&&crate::visibility::auto_hide();
        if self.auto_hide{timer(self.bar,TRACK,if self.hooks.cloak.is_null(){90}else{250});}
        self.follow();
    }
    // WinEvents drive the animation. A lightweight fallback only runs
    // when auto-hide is enabled and no session lock is active.
    fn follow(&mut self){
        if self.locked{return;}
        if self.hidden{
            if !strip::fullscreen(){self.foreground();}
            return;
        }
        let task=strip::tray();
        if task!=self.hooks.shell{
            self.hooks.connect();self.reflow();
        }
        let crop=crate::visibility::view(self.layout.slot,task);
        if crop!=self.crop{
            let revealing=self.crop.is_none()&&crop.is_some();
            self.crop=crop;
            if crop.is_none(){
                self.cancel_drag();self.tooltip.hide();show(self.bar,false);
            }else{
                self.paint_bar();
                if revealing{self.reflow();}
            }
        }else if crop.is_none()&&self.layout.slot==Slot::default()&&!task.is_null()
            &&tick().saturating_sub(self.last_search)>500{
            let b=strip::bounds(task);let m=strip::monitor(task).rcMonitor;
            if !crate::visibility::cloaked(task)&&b.top>=m.top-1&&b.bottom<=m.bottom+1{self.reflow();}
        }
        self.keep_visible();
    }
    fn keep_visible(&self){
        if !self.locked&&!self.hidden&&self.layout.width>0&&self.drag.is_none()&&self.hooks.shell==strip::tray(){
            crate::visibility::restore(self.bar,self.hooks.shell);
        }
    }
    fn accept_slot(&mut self,slot:Slot){
        // Never replace a stable slot with an offscreen accessibility sample.
        let task=self.hooks.shell;
        if !task.is_null(){
            let b=strip::bounds(task);let m=strip::monitor(task).rcMonitor;
            if crate::visibility::cloaked(task)||b.bottom>m.bottom+1||b.top<m.top-1||unsafe{IsWindowVisible(task)==0}{
                self.follow();return;
            }
            if slot.width()>0&&!crate::visibility::valid_previous(slot,b,
                unsafe{windows_sys::Win32::UI::HiDpi::GetDpiForWindow(task).max(96)}){
                timer(self.bar,ARRANGE,90);return;
            }
        }
        if slot.width()==0{
            if let Some(wait)=crate::visibility::retry(self.retries){
                self.retries+=1;timer(self.bar,RETRY_SLOT,wait);
            }
            if crate::visibility::defer_empty(slot,self.retries)&&crate::visibility::keep_previous(self.layout.slot,self.hooks.shell){
                self.keep_visible();return;
            }
        }else{
            self.retries=0;stop_timer(self.bar,RETRY_SLOT);
        }
        self.set_slot(slot);
    }
    fn set_slot(&mut self,slot:Slot){
        if self.drag.is_some(){self.arrange_due=true;return;}
        let next=strip::layout_weather(&self.prefs,slot,self.online.weather.is_some());
        let changed=self.layout!=next;
        self.layout=next;
        if changed{self.gesture=Gesture::default();self.tooltip.hide();
            if self.menu<COUNT&&self.layout.cells.iter().any(|c|c.id==self.menu){self.anchor=self.layout.anchor(self.menu);}
        }
        if changed||self.canvas.is_none()||unsafe{IsWindowVisible(self.bar)==0}{self.paint_bar();}
        self.keep_visible();
    }
    fn schedule(&mut self){
        if self.locked{stop_timer(self.bar,CLOCK_TICK);self.rate=0;return;}
        let next=cadence(&self.prefs,self.menu,self.frame.saver,idle(),self.hidden||self.layout.width==0);
        if next==self.rate{return;}
        self.rate=next;unsafe{
            KillTimer(self.bar,CLOCK_TICK);
            SetCoalescableTimer(self.bar,CLOCK_TICK,next,None,if self.menu==COUNT{(next/10).min(500)}else{25});
        }
    }
    fn sample(&self,reset:bool,fast:bool){
        if !self.locked{self.worker.measure(self.prefs,self.menu,reset,fast);}
    }
    fn sample_now(&mut self){
        if self.locked{return;}
        if tick().saturating_sub(self.last_search)>30000{
            self.hooks.connect();self.reflow();
        }
        if self.hooks.cloak.is_null()&&self.auto_hide!=crate::visibility::auto_hide(){self.tracking();}
        if self.hidden!=strip::fullscreen(){self.foreground();}
        self.follow();
        self.sample(false,false);
    }
    fn paint_bar(&mut self){
        let l=&self.layout;let slot=l.slot;
        if self.locked||self.hidden||l.width==0||slot.height()<1{
            self.crop=None;
            show(self.bar,false);return;
        }
        self.crop=crate::visibility::view(slot,self.hooks.shell);
        let Some(crop)=self.crop else{show(self.bar,false);return;};
        let Some(s)=surface(&mut self.canvas,l.width,slot.height(),slot.dpi,true)else{return;};
        let x=self.drag.as_ref().filter(|d|d.moving).map_or(l.x,|d|d.next);
        s.begin(0);
        graphs::strip(s,&self.style,l,&self.prefs,&self.frame,&self.history,&self.online,self.gesture);
        if s.finish()&&s.present(self.bar,x,crop){
            show(self.bar,true);
            if self.frame_retries!=0{self.frame_retries=0;stop_timer(self.bar,RETRY_FRAME);}
        }else{
            // The compositor retains the last valid bitmap while the new
            // render target is unavailable. Do not explicitly hide it.
            self.canvas=None;
            if let Some(delay)=crate::visibility::retry(self.frame_retries){
                self.frame_retries+=1;timer(self.bar,RETRY_FRAME,delay);
            }
        }
    }
    fn paint_popup(&mut self){
        if self.menu>=COUNT{return;}
        let dpi=self.layout.slot.dpi.max(dpi(self.bar));
        let m=strip::monitor(self.bar);let mut work=m.rcWork;
        let bottom=self.anchor.y>=(m.rcMonitor.top+m.rcMonitor.bottom)/2;
        let reserved=self.layout.slot.height();
        if bottom{work.bottom=work.bottom.min(m.rcMonitor.bottom-reserved);}
        else{work.top=work.top.max(m.rcMonitor.top+reserved);}
        let w=width(self.menu);let max_h=((work.bottom-work.top-16).max(1)*96/dpi as i32).max(130);
        let plan=Plan::new(self.menu,&self.prefs,&self.frame,&self.online);
        let h=plan.height.min(max_h);let (width,height)=(px(w,dpi),px(h,dpi));
        self.max_scroll=plan.height-h;self.focus.scroll=self.focus.scroll.clamp(0,self.max_scroll);
        self.focus.targets=plan.targets(self.menu,self.focus.scroll);
        let x=(self.anchor.x-width/2).clamp(work.left+6,(work.right-width-6).max(work.left+6));
        let y=if bottom{work.bottom-height-px(6,dpi)}else{work.top+px(6,dpi)};
        let Some(s)=surface(&mut self.page,width,height,dpi,false)else{return;};
        let rows=self.ranking.items(self.menu,tick());
        let mut panel=Panel{s,c:&self.palette,p:&self.prefs,f:&self.frame,online:&self.online,hist:&self.history,id:self.menu,
            state:&self.focus,rows,hits:std::mem::take(&mut self.hits),w:w as f32,height:h as f32,y:0.};
        panel.hits.clear();s.begin(self.palette.bg);panel.paint(&plan);
        self.hits=panel.hits;
        self.plots.clear();self.plots.extend(plan.plots(self.focus.scroll));
        if !s.finish(){self.page=None;return;}
        let old=strip::bounds(self.popup);
        if (old.left,old.top,old.right-old.left,old.bottom-old.top)!=(x,y,width,height){
            unsafe{SetWindowPos(self.popup,HWND_TOPMOST,x,y,width,height,SWP_NOACTIVATE|SWP_NOREDRAW);}
        }
        let alpha=if self.palette.high||self.prefs[Appearance]!=3{255}else{unsafe{
            use windows_sys::Win32::System::Registry::*;
            let mut enabled=1u32;let mut size=4;
            RegGetValueW(HKEY_CURRENT_USER,crate::wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize").as_ptr(),crate::wide("EnableTransparency").as_ptr(),RRF_RT_REG_DWORD,null_mut(),(&mut enabled as *mut u32).cast(),&mut size);
            let(mut opacity,mut flags)=(0,0);
            if enabled==0{255}else if GetLayeredWindowAttributes(self.hooks.shell,null_mut(),&mut opacity,&mut flags)!=0&&flags&LWA_ALPHA!=0{opacity.max(222)}else{238}
        }};
        let tip=(self.anchor.x-x).clamp(px(18,dpi),width-px(18,dpi));
        let shape=(width,height,tip,bottom,alpha,dpi);
        if self.outline!=Some(shape){
            unsafe{
                // Un seul contour natif pour la pointe et le panneau, sans fenêtre superposée.
                let a=px(8,dpi);
                let (top,base,edge)=if bottom{(0,height-a,height)}else{(a,a,0)};
                let mut pts=[POINT{x:tip-a,y:base},POINT{x:tip,y:edge},POINT{x:tip+a,y:base}];
                let region=CreateRoundRectRgn(0,top,width+1,if bottom{base+1}else{height+1},2*a,2*a);
                let arrow=CreatePolygonRgn(pts.as_mut_ptr(),3,WINDING);
                if !region.is_null()&&!arrow.is_null(){CombineRgn(region,region,arrow,RGN_OR);}
                if !arrow.is_null(){DeleteObject(arrow);}
                if !region.is_null()&&SetWindowRgn(self.popup,region,0)==0{DeleteObject(region);}
                if SetLayeredWindowAttributes(self.popup,0,alpha,LWA_ALPHA)!=0{self.outline=Some(shape);}
            }
        }
        self.position_gear(w,h,dpi);
        redraw(self.popup);
    }
    fn pop(&mut self,id:usize,anchor:POINT,activate:bool){
        if id>=COUNT||self.locked{return;}
        self.tooltip.hide();self.action_tip.hide();
        self.cancel_lift();
        self.focus=Interaction{span:self.focus.span,pinned:self.focus.pinned,..Default::default()};
        self.online.expire(tick());
        if matches!(id,WEATHER|ASTRO)&&self.online.no_position{self.online.next_weather=0;self.online.no_position=false;self.online.failed_weather=false;}
        self.menu=id;self.anchor=anchor;
        self.match_bar();
        let title=self.frame.title(id,&self.prefs);
        unsafe{SetWindowTextW(self.popup,wide(title).as_ptr());}
        frame(self.popup,self.palette.dark,false);plain_outline(self.popup);
        self.paint_popup();
        unsafe{UpdateWindow(self.popup);}
        show(self.popup,true);
        if activate{unsafe{if SetForegroundWindow(self.popup)!=0&&GetForegroundWindow()==self.popup{SetFocus(self.popup);}}}
        self.schedule();self.sample(false,true);self.fetch(false);
        if id==POWER{timer(self.bar,QUICK,350);}
    }
    fn close(&mut self){
        if self.menu>=COUNT{return;}
        self.cancel_lift();
        if self.menu==POWER{self.worker.cool();}
        self.menu=COUNT;self.focus.pinned=false;self.action_tip.hide();
        self.gear_tip.hide();self.button_pos=(0,0,0);
        self.page=None;self.hits.clear();stop_timer(self.bar,QUICK);show(self.popup,false);
        self.schedule();
    }
    fn foreground(&mut self){self.update_foreground(false);}
    fn update_foreground(&mut self,confirmed:bool){
        // Explorer temporarily hands the foreground to transition surfaces.
        // Don't blank a visible strip on a single transient fullscreen event.
        let candidate=strip::fullscreen();
        let defer=crate::visibility::defer_fullscreen(self.hidden,candidate,confirmed);
        if defer{timer(self.bar,CONFIRM_FULLSCREEN,120);}else{stop_timer(self.bar,CONFIRM_FULLSCREEN);}
        let hidden=candidate&&!defer;
        if hidden!=self.hidden{
            self.hidden=hidden;
            self.paint_bar();self.schedule();
            if !hidden{self.reflow();self.sample(false,true);}
        }
        self.keep_visible();
        if self.drag.is_some()&&(!self.drag.is_some_and(|d|d.moving)||!key(VK_LBUTTON)){self.cancel_drag();}
        if self.menu<COUNT&&!self.focus.pinned{
            let target=unsafe{GetForegroundWindow()};
            if target!=self.popup&&target!=self.bar{self.close();}
        }
    }
    fn fetch(&mut self,received:bool){
        if self.locked||self.menu==COUNT{return;}
        let (ip,wx)=self.online.needs(&self.prefs,&self.frame,self.menu);
        // Wait for a current adapter sample for a public IP; weather is initiated
        // only by deliberate activation of one of its two panels.
        self.worker.network(self.bar,&mut self.online,self.generation,self.prefs,ip&&received,wx&&!received,tick(),self.frame.index);
    }
    fn received(&mut self){
        let Some(message)=take(&self.worker.readings)else{return;};
        if self.locked||message.settings!=self.prefs{return;}
        let f=message.frame;
        if self.frame.index!=0&&f.index!=self.frame.index{
            self.generation+=1;self.online.network_changed();
        }
        self.online.expire(f.ms);self.frame=f;
        if self.layout.cells.iter().any(|c|c.id==WEATHER&&c.w!=strip::weather_width(&self.prefs,self.online.weather.is_some())){
            self.set_slot(self.layout.slot);
        }
        let now=tick();
        if self.online.renew(&self.prefs,now)&&self.layout.cells.iter().any(|cell|cell.id==WEATHER){
            self.worker.network(self.bar,&mut self.online,self.generation,self.prefs,false,true,now,self.frame.index);
        }
        if let Some(rows)=message.rows{self.ranking=rows;}
        if message.cold&&self.menu==message.job_id{timer(self.bar,QUICK,205);}
        if self.frame.uptime==0{
            self.paint_bar();return;
        }
        record(&mut self.history,&self.frame,&self.prefs);
        if let Some(body)=self.alarms.read(&self.prefs,&self.frame){
            if toast(Some(&body)).is_err(){notification(self.bar,&self.prefs,NIM_MODIFY,Some(("Tars",&body)));}
        }
        self.paint_bar();
        if self.menu<COUNT{
            self.paint_popup();
            if self.menu==message.job_id{self.fetch(true);}
        }
        self.schedule();
    }
    fn data(&mut self){
        let Some((id,v))=take(&self.worker.internet)else{return;};
        self.online.busy=false;
        if self.locked{return;}if self.generation!=id{self.fetch(false);return;}
        self.online=v;self.online.expire(tick());
        if let Some(position)=self.online.position(&self.prefs){settings::auto_position(Some(position));}
        self.set_slot(self.layout.slot);
        if matches!(self.menu,WEATHER|ASTRO){self.fetch(false);}
        if !self.prefs.on(Wan)||self.prefs.on(Privacy){self.online.clear_ip();}
        if self.menu<COUNT{self.paint_popup();}
        self.paint_bar();
    }
    fn reload(&mut self,options:bool){
        if options{
            let previous=self.prefs;self.prefs=Prefs::load();if self.prefs.rules!=previous.rules{self.alarms=Alarms::default();}
            self.button_pos=(0,0,0);self.action_tip.hide();self.tooltip.hide();
            if !self.gear.is_null(){unsafe{SetWindowTextW(self.gear,wide(self.prefs.t("Réglages","Settings")).as_ptr());}}
            self.generation+=1;
            if previous[Adapter]!=self.prefs[Adapter]||!self.prefs.on(Location)||previous.cities!=self.prefs.cities||[CityIndex,Manual,Latitude,Longitude].iter().any(|&k|self.prefs[k]!=previous[k]){
                self.online.network_changed();
            }
            if self.prefs.on(Privacy)||!self.prefs.on(Wan){self.online.clear_ip();}
            if !self.prefs.on(Processes){self.ranking=Ranking::default();}
            if previous[Activity]!=self.prefs[Activity]||previous[Excluded]!=self.prefs[Excluded]{
                for point in &mut self.history{point.stats[DISK]=(-1.,-1.);}
            }
            if previous[Adapter]!=self.prefs[Adapter]{
                for point in &mut self.history{point.stats[NET]=(-1.,-1.);}
            }
            let slot=self.layout.slot;self.set_slot(slot);
            self.sample(false,true);self.schedule();
            notification(self.bar,&self.prefs,NIM_MODIFY,None);
        }
        self.palette=Theme::new(&self.prefs,self.prefs.dark(true));
        self.style=Theme::new(&self.prefs,system_dark(false));self.match_bar();
        frame(self.popup,self.palette.dark,false);plain_outline(self.popup);
        self.paint_bar();self.paint_popup();
    }
    fn lock(&mut self,state:bool){
        if self.locked==state{return;}
        self.locked=state;self.tracking();
        if state{
            self.cancel_drag();self.close();self.worker.cool();self.generation+=1;
            self.online.network_changed();self.ranking=Ranking::default();
            self.alarms=Alarms::default();self.tooltip.hide();show(self.bar,false);
            self.canvas=None;self.history.clear();stop_timer(self.bar,QUICK);
        }else{self.hidden=strip::fullscreen();self.reflow();self.sample(true,true);}
        self.schedule();
    }
}
include!("input.rs");
include!("gear.rs");
unsafe extern "system" fn bar_proc(h:HWND,msg:u32,w:usize,l:isize)->isize{
    if msg>=0xc000&&access(|a|msg==a.taskbar){
        timer(h,REBUILD,500);return 0;
    }
    match msg{
        WM_PAINT=>{let mut ps=PAINTSTRUCT::default();BeginPaint(h,&mut ps);EndPaint(h,&ps);return 0;}
        WM_ERASEBKGND=>return 1,
        WM_MOUSEACTIVATE=>return MA_NOACTIVATE as isize,
        WM_SETCURSOR=>{if access(|a|a.drag.is_some_and(|d|d.moving)){SetCursor(LoadCursorW(null_mut(),IDC_HAND));}else{cursor(true);}return 1;}
        WM_MOUSEMOVE=>{watch(h);access(|a|a.hover_bar(xy(l)));return 0;}
        MOUSE_LEAVE=>{access(|a|{if a.drag.is_some_and(|d|!d.moving){a.cancel_drag();}if a.drag.is_none(){a.gesture.hot=None;a.tooltip.hide();a.paint_bar();}});return 0;}
        WM_LBUTTONDOWN=>{access(|a|{a.tooltip.hide();a.begin_drag(xy(l));});return 0;}
        WM_LBUTTONUP=>{access(|a|a.release_bar(xy(l)));return 0;}
        WM_RBUTTONUP|RIGHT_CLICK=>{context(h);return 0;}
        WM_CAPTURECHANGED|WM_CANCELMODE=>{access(|a|a.cancel_drag());return 0;}
        WM_MOUSEWHEEL=>{
            access(|a|{if a.menu<COUNT{a.scroll(-wheel(w)/2);}});return 0;
        }
        WM_TIMER=>{
            if w!=CLOCK_TICK{stop_timer(h,w);}
            access(|a|match w{
                CLOCK_TICK=>a.sample_now(),
                TRACK=>{
                    a.follow();
                    if a.auto_hide{
                        let sliding=a.crop.is_some_and(|s|s.height<a.layout.slot.height());
                        timer(h,TRACK,if sliding{16}else if a.hooks.cloak.is_null(){90}else{250});
                    }
                },
                CONFIRM_FULLSCREEN=>a.update_foreground(true),
                ARRANGE|RETRY_SLOT=>a.reflow(),
                CHECK_DRAG=>{
                    if a.drag.is_some(){
                        if GetCapture()!=a.bar||GetAsyncKeyState(VK_LBUTTON as i32)>=0||GetAsyncKeyState(VK_ESCAPE as i32)<0{
                            a.cancel_drag();
                        }else{timer(h,CHECK_DRAG,80);}
                    }
                },
                RETRY_FRAME=>a.paint_bar(),
                QUICK=>a.sample(false,true),
                COPIED=>{a.focus.copied=Action::None;a.paint_popup();}
                REBUILD=>{
                    a.hooks.connect();a.tracking();
                    notification(h,&a.prefs,NIM_ADD,None);a.reflow();
                }
                SNAP=>{a.tracking();a.reload(false);a.reflow();}
                _=>{}
            });return 0;
        }
        WM_DPICHANGED|WM_DISPLAYCHANGE|WM_SETTINGCHANGE|WM_THEMECHANGED|WM_SYSCOLORCHANGE=>{
            timer(h,SNAP,120);return 0;
        }
        WM_POWERBROADCAST=>{
            if w as u32==PBT_APMSUSPEND{access(|a|a.lock(true));}
            else if w as u32==PBT_APMRESUMEAUTOMATIC{access(|a|a.lock(false));}
            return 1;
        }
        WM_WTSSESSION_CHANGE=>{
            if w as u32==WTS_SESSION_LOCK{access(|a|a.lock(true));}
            if w as u32==WTS_SESSION_UNLOCK{access(|a|a.lock(false));}
            return 0;
        }
        WM_DEVICECHANGE=>{crate::telemetry::devices_changed();return 1;}
        NOTIFY=>{
            match l as u32{
                WM_LBUTTONUP|0x400|0x401=>access(|a|{
                    if a.menu==ALL{a.close();}else{
                        let pt=if l as u32==WM_LBUTTONUP{pointer()}else{a.layout.anchor(ALL)};
                        a.pop(ALL,pt,true);
                    }
                }),
                WM_RBUTTONUP|WM_CONTEXTMENU=>send(h,RIGHT_CLICK,0,0),
                _=>{}
            }return 0;
        }
        RESTACK=>{QUEUED.with(|q|q.set(false));access(|a|a.follow());return 0;}
        HEALTH=>{
            // Non-identifying flags for the installed application's local smoke test.
            return access(|a|{
                let mut value=(a.menu as isize)&15;
                if a.online.weather.is_some(){value|=16;}
                if a.online.failed_weather{value|=32;}
                if a.online.no_position{value|=1isize<<32;}
                if a.online.busy{value|=64;}
                if a.frame.cpu>=0.{value|=128;}
                if a.frame.gpu>=0.{value|=256;}
                if !a.ranking.items(a.menu,tick()).is_empty(){value|=512;}
                if a.frame.temp>0.{value|=1024;}
                if a.frame.watts>0.{value|=2048;}
                if a.frame.power>0.{value|=4096;}
                if !GetCapture().is_null(){value|=8192;}
                if a.drag.is_some(){value|=16384;}
                value|(((a.history.back().map(|pt|pt.ms/1000).unwrap_or(0)&0x7fff)as isize)<<16)
            });
        }
        SHOW=>{
            if w<COUNT&&w!=CLOCK{access(|a|a.pop(w,a.layout.anchor(w),true));}
            else if w==COUNT{send(h,OPEN,0,0);}
            else if w==COUNT+1{access(|a|a.close());}
            return 0;
        }
        OPEN=>{
            let Some((prefs,drives,pos))=access(|a|{
                a.close();let mut drives=Vec::new();
                for i in 0..26{if a.frame.disks[i]>0.||a.prefs[Excluded]&(1<<i)!=0{let mut name=a.frame.drive(i);
                    if a.frame.labels[i].is_empty(){
                        let letter=(65+i as u8)as char;
                        let alias=registry(APP_KEY,&format!("VolumeAlias{letter}"));
                        let alias=String::from_utf16_lossy(&alias.chunks_exact(2).map(|s|u16::from_le_bytes([s[0],s[1]])).collect::<Vec<_>>());
                        let label=alias.trim_matches('\0').trim();
                        let label=if !label.is_empty(){label}else if a.prefs[Excluded]&(1<<i)!=0{a.prefs.t("Disque exclu","Excluded drive")}else{a.prefs.t("Disque local","Local disk")};
                        name=format!("{label} ({letter}:)");
                    }
                    drives.push((i,name));}}
                Some((a.prefs,drives,a.online.position(&a.prefs)))
            })else{return 0;};
            settings::show(h,prefs,drives,w.min(settings::ABOUT),None);settings::auto_position(pos);return 0;
        }
        OPTIONS=>{access(|a|a.reload(true));return 0;}
        SAMPLES=>{access(|a|a.received());return 0;}
        DATA=>{access(|a|a.data());return 0;}
        GEOMETRY=>{
            access(|a|{
                if let Some(slot)=take(&a.worker.slot){a.accept_slot(slot);a.schedule();}
            });return 0;
        }
        FOREGROUND=>{access(|a|a.foreground());return 0;}
        HIDE=>{access(|a|{if !a.focus.pinned&&GetForegroundWindow()!=a.popup{a.close();}});return 0;}
        WM_CLOSE=>{
            let cfg=settings::window();
            if !cfg.is_null(){DestroyWindow(cfg);}
            let popup=access(|a|{
                a.cancel_drag();a.close();
                WTSUnRegisterSessionNotification(h);
                notification(h,&a.prefs,NIM_DELETE,None);
                a.popup
            });
            if !popup.is_null(){DestroyWindow(popup);}
            DestroyWindow(h);return 0;
        }
        WM_DESTROY=>{PostQuitMessage(0);return 0;}
        _=>{}
    }
    DefWindowProcW(h,msg,w,l)
}
unsafe extern "system" fn panel_proc(h:HWND,msg:u32,w:usize,l:isize)->isize{
    match msg{
        WM_TIMER if w==CHECK_DRAG=>{
            stop_timer(h,CHECK_DRAG);
            access(|a|if a.focus.lift.is_some(){
                if GetCapture()!=h||GetAsyncKeyState(VK_LBUTTON as i32)>=0||GetAsyncKeyState(VK_ESCAPE as i32)<0{
                    a.cancel_lift();a.paint_popup();
                }else{timer(h,CHECK_DRAG,120);}
            });
            return 0;
        }
        WM_DRAWITEM if w==GEAR&&l!=0=>{
            let draw=&*(l as *const windows_sys::Win32::UI::Controls::DRAWITEMSTRUCT);
            access(|a|{if let Some(s)=a.page.as_ref(){
                let(x,y,edge)=a.button_pos;
                BitBlt(draw.hDC,0,0,edge,edge,s.hdc(),x,y,SRCCOPY);
            }});
            return 1;
        }
        WM_COMMAND if w&0xffff==GEAR=>{access(|a|a.action(Action::Settings));return 0;}
        WM_PAINT=>{
            let mut ps=PAINTSTRUCT::default();let dc=BeginPaint(h,&mut ps);
            access(|a|{if let Some(s)=a.page.as_ref(){s.blit(dc,0,0);}});
            EndPaint(h,&ps);return 0;
        }
        WM_ERASEBKGND=>return 1,
        WM_MOUSEMOVE=>{watch(h);access(|a|{if a.focus.lift.is_some()&&w&1==0{a.cancel_lift();a.paint_popup();}else{a.move_mouse(xy(l));}});return 0;}
        MOUSE_LEAVE=>{access(|a|{a.action_tip.hide();if a.focus.lift.is_some(){return;}a.focus.down=Action::None;a.focus.pointer=None;a.focus.hot=Action::None;a.paint_popup();});return 0;}
        WM_LBUTTONDOWN=>{
            watch(h);access(|a|a.press_tile(xy(l)));return 0;
        }
        WM_LBUTTONUP=>{
            let action=access(|a|{
                let(x,y)=a.at(xy(l));let hit=a.hit(x,y);
                let old=std::mem::take(&mut a.focus.down);
                a.update_lift(x,y);
                if let Some(d)=a.focus.lift.take().filter(|d|d.active){
                    if let Some(dest)=d.dest.filter(|&k|k!=d.src){
                        a.focus.tile=Some(d.src);return Action::Tile(dest);
                    }
                    return Action::None;
                }
                if old==hit{hit}else{Action::None}
            });
            stop_timer(h,CHECK_DRAG);
            if GetCapture()==h{ReleaseCapture();}
            access(|a|a.action(action));return 0;
        }
        WM_CAPTURECHANGED|WM_CANCELMODE=>{access(|a|{if a.focus.lift.is_some()||a.focus.down!=Action::None{a.cancel_lift();a.paint_popup();}});return 0;}
        WM_SETCURSOR=>{cursor(access(|a|{
            let mut pt=pointer();ScreenToClient(h,&mut pt);let (x,y)=a.at(pt);
            a.focus.lift.is_some()||a.focus.hot!=Action::None||a.hits.iter().any(|t|matches!(t.action,Action::Tile(_))&&t.contains(x,y))
        }));return 1;}
        WM_RBUTTONUP=>{access(|a|send(a.bar,RIGHT_CLICK,0,0));return 0;}
        WM_MOUSEWHEEL=>{access(|a|{a.scroll(-wheel(w)/2);if a.focus.lift.is_some(){let mut pt=pointer();ScreenToClient(h,&mut pt);a.move_mouse(pt);}});return 0;}
        WM_ACTIVATE if w&0xffff==0=>{access(|a|send(a.bar,HIDE,0,0));return 0;}
        WM_KEYDOWN=>{access(|a|a.keyboard(w as u16));return 0;}
        WM_CLOSE=>{access(|a|a.close());return 0;}
        _=>{}
    }
    DefWindowProcW(h,msg,w,l)
}
include!("tile_checks.rs");
fn launch(first:Option<usize>,p:Prefs)->bool{unsafe{
    if !register(install::CLASS,Some(bar_proc),0)||!register(PANEL,Some(panel_proc),0){return false;}
    let bar=CreateWindowExW(WS_EX_LAYERED|WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW|WS_EX_TOPMOST,wide(install::CLASS).as_ptr(),wide("Tars").as_ptr(),WS_POPUP,0,0,0,0,null_mut(),null_mut(),instance(),null());
    let panel=CreateWindowExW(WS_EX_LAYERED|WS_EX_TOOLWINDOW|WS_EX_TOPMOST,wide(PANEL).as_ptr(),null(),WS_POPUP|WS_CLIPCHILDREN,0,0,0,0,null_mut(),null_mut(),instance(),null());
    if bar.is_null()||panel.is_null(){return false;}
    let Some(app)=App::new(bar,panel,p)else{return false;};
    APP.with(|state|state.replace(Some(app)));
    access(|a|a.boot());
    if let Some(id)=first{send(bar,SHOW,id,0);}
    let mut msg=MSG::default();
    while GetMessageW(&mut msg,null_mut(),0,0)>0{
        if !settings::dispatch_settings(&msg){dispatch(&msg);}
    }
    APP.with(|s|s.take());true
}}
pub fn run(args:&[String])->bool{unsafe{
    let p=Prefs::load();let option=args.get(1).map(|s|s.as_str()).unwrap_or("");
    let take=match option{
        "--settings"=>Some(COUNT),
        "--menu"=>args.get(2).and_then(|v|v.parse::<usize>().ok()).filter(|v|*v<COUNT&&*v!=CLOCK),
        "--hide"=>Some(COUNT+1),
        _=>None,
    };
    if option=="--track-test"{return crate::visibility::track_test();}
    if option=="--quit"{return install::stop();}
    if option=="--uninstall"{return install::uninstall(&p);}
    if option=="--rollback"{return install::rollback();}
    if option=="--update-locked"{
        return !install::installed()&&install::deploy(true);
    }
    if !install::installed()&&(option=="--install"||option.is_empty()&&install::current().file_stem().is_some_and(|s|[format!("Tars {VERSION}"),format!("Tars.{VERSION}")].iter().any(|name|s==std::ffi::OsStr::new(name)))){
        let ok=install::deploy(false);
        if !ok{error(&p,"Installation impossible. Vérifie le dossier Tars et les raccourcis du menu Démarrer.","Installation failed. Check the Tars folder and Start menu shortcuts.");}
        return ok;
    }
    let mutex=CreateMutexW(null(),0,wide(r"Local\NicolasRichard.Tars31").as_ptr());
    if mutex.is_null(){return false;}
    let already=GetLastError()==ERROR_ALREADY_EXISTS;
    let ok=if already{
        let h=install::find();
        if let Some(cmd)=take{send(h,SHOW,cmd,0);}
        !h.is_null()
    }else{launch(take,p)};
    CloseHandle(mutex);ok
}}
