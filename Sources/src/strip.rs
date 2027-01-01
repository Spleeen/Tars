// Tars - Placement, compactage et glissement sur la barre des tâches - 01/01/2027 - Nicolas Richard
use crate::{draw::px,model::*,wide};
use std::ptr::{null,null_mut};
use windows::{core::{Interface,IUnknown},Win32::{System::{Com::*,Variant::*},UI::Accessibility::*,Foundation::HWND as Window}};
use windows_sys::Win32::{Foundation::*,Graphics::Gdi::*,UI::{WindowsAndMessaging::*,HiDpi::*}};
#[derive(Default,Copy,Clone,PartialEq,Eq,Debug)]
pub struct Slot{pub left:i32,pub right:i32,pub top:i32,pub bottom:i32,pub dpi:u32}
impl Slot{
    pub fn width(&self)->i32{(self.right-self.left).max(0)}
    pub fn height(&self)->i32{(self.bottom-self.top).max(0)}
    pub fn limit(&self,w:i32,x:i32)->i32{x.clamp(self.left,(self.right-w).max(self.left))}
}
pub fn tray()->HWND{unsafe{FindWindowW(wide("Shell_TrayWnd").as_ptr(),null())}}
unsafe fn child(h:HWND,name:&str)->HWND{
    if h.is_null(){null_mut()}else{FindWindowExW(h,null_mut(),wide(name).as_ptr(),null())}
}
pub fn bounds(h:HWND)->RECT{let mut b=RECT::default();if !h.is_null(){unsafe{GetWindowRect(h,&mut b);}}b}
pub fn monitor(h:HWND)->MONITORINFO{
    let mut m=MONITORINFO{cbSize:std::mem::size_of::<MONITORINFO>()as u32,..Default::default()};
    unsafe{GetMonitorInfoW(MonitorFromWindow(h,MONITOR_DEFAULTTOPRIMARY),&mut m);}m
}
fn exclusive(r:RECT,m:RECT,style:u32,zoomed:bool)->bool{
    !zoomed&&(style&WS_CAPTION)==0&&
        r.left<=m.left&&r.top<=m.top&&r.right>=m.right&&r.bottom>=m.bottom
}
#[test]
fn maximized_borderless_is_not_exclusive(){
    let m=RECT{left:0,top:0,right:1920,bottom:1080};
    assert!(!exclusive(m,m,WS_POPUP,true));
    assert!(!exclusive(RECT{bottom:1078,..m},m,WS_POPUP,false));
    assert!(!exclusive(m,m,WS_CAPTION,false));
    assert!(exclusive(m,m,WS_POPUP,false));
}
pub fn fullscreen()->bool{unsafe{
    let h=GetForegroundWindow();let task=tray();
    if h.is_null()||h==task||h==GetShellWindow()||IsIconic(h)!=0{return false;}
    let mut name=[0u16;80];let n=GetClassNameW(h,name.as_mut_ptr(),80);
    if matches!(String::from_utf16_lossy(&name[..n.max(0)as usize]).as_str(),"Progman"|"WorkerW"){return false;}
    let m=monitor(task).rcMonitor;let r=bounds(h);
    exclusive(r,m,GetWindowLongW(h,GWL_STYLE)as u32,IsZoomed(h)!=0)
}}
fn largest(b:RECT,panels:&mut[(i32,i32)],dpi:u32)->Slot{
    let mut result=Slot{dpi,top:b.top,bottom:b.bottom,..Default::default()};
    let margin=px(8,dpi);
    panels.sort_unstable();let mut at=b.left;
    for &(x,y)in panels.iter().chain(std::iter::once(&(b.right,b.right))){
        if x-at-2*margin>0&&x-at-2*margin>=result.width(){result.left=at+margin;result.right=x-margin;}
        at=at.max(y);
    }
    result
}
unsafe fn read_msaa(parent:&IAccessible,b:RECT,items:&mut Vec<(i32,i32)>,depth:u8){
    if depth>4{return}
    let count=parent.accChildCount().unwrap_or(0);
    if !(1..=512).contains(&count){return}
    let mut children:Vec<VARIANT>=(0..count).map(|_|VARIANT::default()).collect();let mut n=0;
    if AccessibleChildren(parent,0,&mut children,&mut n).is_err(){return}
    for v in children.iter().take(n.max(0)as usize){
        let resolved=IUnknown::try_from(v).ok().and_then(|i|i.cast::<IAccessible>().ok());
        let current=resolved.as_ref().unwrap_or(parent);
        let id=VARIANT::from(0i32);
        let (mut x,mut y,mut w,mut h)=(0,0,0,0);
        let res=current.accLocation(&mut x,&mut y,&mut w,&mut h,if resolved.is_some(){&id}else{v});
        if res.is_ok()&&w>=4&&w<b.right-b.left-2&&h>=4&&x+w>b.left&&x<b.right&&y+h>b.top&&y<b.bottom{
            items.push((x,x+w));
        }else if let Some(inner)=resolved{read_msaa(&inner,b,items,depth+1);}
    }
}
#[allow(non_upper_case_globals)] // Windows SDK constant spelling
unsafe fn read_uia(walker:&IUIAutomationTreeWalker,node:&IUIAutomationElement,b:RECT,items:&mut Vec<(i32,i32)>,depth:usize,limit:&mut usize){
    if depth>8||*limit==0{return}
    let mut child=walker.GetFirstChildElement(node);
    while let Ok(c)=child{
        if *limit==0{break}*limit-=1;
        if let Ok(r)=c.CurrentBoundingRectangle(){
            let w=r.right-r.left;
            if r.bottom>b.top&&r.top<b.bottom&&w>2&&r.right>b.left&&r.left<b.right&&!c.CurrentIsOffscreen().unwrap_or_default().as_bool(){
                if w<b.right-b.left-2&&matches!(c.CurrentControlType().unwrap_or_default(),UIA_ButtonControlTypeId|UIA_ListItemControlTypeId|UIA_MenuItemControlTypeId|UIA_CheckBoxControlTypeId|UIA_EditControlTypeId|UIA_TextControlTypeId){
                    items.push((r.left,r.right));
                }else{read_uia(walker,&c,b,items,depth+1,limit);}
            }
        }
        child=walker.GetNextSiblingElement(&c);
    }
}
pub fn locate()->Slot{unsafe{
    let h=tray();
    if h.is_null()||IsWindowVisible(h)==0{return Slot::default();}
    let bar=bounds(h);let m=monitor(h).rcMonitor;let dpi=GetDpiForWindow(h).max(96);
    if bar.right-bar.left<bar.bottom-bar.top||bar.bottom-bar.top<px(28,dpi)||bar.bottom>m.bottom+1||bar.top<m.top-1{return Slot::default();}
    let rebar=child(h,"ReBarWindow32");
    let switch=child(if rebar.is_null(){h}else{rebar},"MSTaskSwWClass");let list=child(switch,"MSTaskListWClass");
    let mut b=if list.is_null(){bar}else{bounds(list)};
    b.top=bar.top;b.bottom=bar.bottom;
    let mut items=Vec::new();
    if !list.is_null(){
        let mut a=null_mut();
        if AccessibleObjectFromWindow(Window(list),OBJID_CLIENT as u32,&IAccessible::IID,&mut a).is_ok()&&!a.is_null(){
            let acc=IAccessible::from_raw(a);read_msaa(&acc,b,&mut items,0);
        }
    }
    if items.is_empty(){
        if let Ok(agent)=CoCreateInstance::<_,IUIAutomation>(&CUIAutomation,None,CLSCTX_INPROC_SERVER){
            if let (Ok(root),Ok(walker))=(agent.ElementFromHandle(Window(h)),agent.ControlViewWalker()){
                b=bar;let mut limit=240;read_uia(&walker,&root,b,&mut items,0,&mut limit);
                let notice=child(h,"TrayNotifyWnd");
                if !items.is_empty()&&!notice.is_null(){let n=bounds(notice);items.push((n.left,n.right));}
            }
        }
    }
    if items.is_empty(){return Slot::default()}
    largest(b,&mut items,dpi)
}}
#[derive(Default,Clone,Debug,PartialEq,Eq)]
pub struct Cell{pub id:usize,pub x:i32,pub w:i32}
#[derive(Default,Clone,Debug,PartialEq,Eq)]
pub struct Layout{
    pub cells:Vec<Cell>,pub slot:Slot,pub x:i32,pub width:i32,pub mode:i32
}
impl Layout{
    pub fn hit(&self,x:i32)->Option<usize>{
        self.cells.iter().position(|v| x>=px(v.x,self.slot.dpi)&&x<px(v.x+v.w,self.slot.dpi))
    }
    pub fn anchor(&self,id:usize)->POINT{
        let center=self.cells.iter().find(|v|v.id==id||v.id==ALL).map(|c|px(c.x+c.w/2,self.slot.dpi)).unwrap_or(self.width/2);
        POINT{x:self.x+center,y:self.slot.top}
    }
}
pub fn weather_width(p:&Prefs,ready:bool)->i32{
    if !ready||!p.on(Location){return 46;}
    let rain=p.on(RainNotice);let details=p.on(ShowWind)||p.on(ShowUv);
    match (rain,details){(true,true)=>104,(true,false)=>82,(false,true)=>90,(false,false)=>44}
}
pub fn layout(p:&Prefs,slot:Slot)->Layout{layout_weather(p,slot,true)}
pub fn layout_weather(p:&Prefs,slot:Slot,ready:bool)->Layout{
    for mode in [p[Mode],1,2,3]{
        let mut cells=Vec::new();let mut x=0;
        if mode==3{
            let w=(slot.width()*96/slot.dpi.max(1)as i32).min(108);
            if w<44{break;}
            cells.push(Cell{id:ALL,x:0,w});x=w;
        }else{
            for id in p.order{if !p.has(id){continue;}
                let w=match (mode,id){
                    (_,WEATHER)=>weather_width(p,ready),(2,CLOCK)=>80,(2,_)=>58,(_,NET)=>82,(_,CLOCK)=>if p.on(ClockSeconds){102}else{82},
                    (1,_)=>50,(_,CPU)=>103,(_,GPU)=>if p.on(BarTemp){132}else{92},
                    (_,RAM)=>62,(_,DISK)=>84,(_,SENSOR)=>90,(_,ASTRO)=>62,_=>64
                };
                cells.push(Cell{id,x,w});x+=w;
            }
        }
        let width=px(x,slot.dpi);
        if width<=slot.width()&&width>0{
            let pos=slot.limit(width,slot.right-width-px(p[Offset],slot.dpi));
            return Layout{cells,slot,x:pos,width,mode}
        }
    }
    Layout{slot,..Default::default()}
}
#[derive(Clone,Copy,Default)]
pub struct Drag{pub index:usize,pub start:i32,pub x:i32,pub moving:bool,pub to:Option<usize>,pub next:i32}
pub fn drag(d:&mut Drag,l:&Layout,x:i32,threshold:i32){
    let delta=x-d.start;if !d.moving&&delta.abs()<threshold{return}
    d.moving=true;
    d.to=l.hit(x-l.x);
    d.next=if d.to.is_some(){l.x}else{l.slot.limit(l.width,d.x+delta)};
}
pub fn drop_item(p:&mut Prefs,l:&Layout,d:&Drag){
    if !d.moving{return;}
    if let Some(to)=d.to{
        if to>=l.cells.len()||d.index>=l.cells.len(){return;}
        let Some(a)=p.order.iter().position(|&i|i==l.cells[d.index].id)else{return};
        let Some(b)=p.order.iter().position(|&i|i==l.cells[to].id)else{return};
        if a<b{p.order[a..=b].rotate_left(1);}else if a>b{p.order[b..=a].rotate_right(1);}
    }else{
        p[Offset]=((l.slot.right-l.width-d.next).max(0)*96+l.slot.dpi as i32/2)/l.slot.dpi.max(1)as i32;
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn compact_forecast(){
        let mut p=Prefs::default();assert_eq!(weather_width(&p,false),46);assert_eq!(weather_width(&p,true),104);
        p[ShowWind]=0;p[ShowUv]=0;assert_eq!(weather_width(&p,true),82);p[RainNotice]=0;assert_eq!(weather_width(&p,true),44);
        assert_eq!((p[GraphStyle],p[DiskStyle]),(1,1));
    }
    #[test]fn safe_geometry(){
        let b=RECT{left:50,top:1040,right:1707,bottom:1080};
        let slot=largest(b,&mut [(50,300),(300,850)],96);assert_eq!((slot.left,slot.width()),(858,841));
        for dpi in [96,120,144,192]{for width in [0,18,40,44,55,126,259,380,601,1920]{
            let mut p=Prefs::default();
            for mask in 1..1<<COUNT{p[Visible]=mask;let l=layout(&p,Slot{left:0,right:width,dpi,..slot});
                assert!(l.width<=width&&l.x>=0&&l.x+l.width<=width);}
        }}
    }
    #[test]fn reorder_and_move(){
        let mut p=Prefs::default();let l=layout(&p,Slot{left:500,right:1700,top:1040,bottom:1080,dpi:96});
        let mut d=Drag{start:l.x+15,x:l.x,..Default::default()};drag(&mut d,&l,l.x+16,4);
        drop_item(&mut p,&l,&d);assert_eq!(p,Prefs::default());
        drag(&mut d,&l,l.x+125,4);drop_item(&mut p,&l,&d);assert_eq!(p.order[0],RAM);
        drag(&mut d,&l,0,4);drop_item(&mut p,&l,&d);assert_eq!(layout(&p,l.slot).x,500);
    }
}
