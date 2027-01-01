// Tars - Réglages Windows et application immédiate sans fermeture - 01/01/2027 - Nicolas Richard
use crate::{model::*,draw::*,wide,native::*,install,strip::monitor};
use std::{cell::RefCell,ptr::{null,null_mut}};
use windows_sys::Win32::{Foundation::*,Graphics::Gdi::*,UI::{Controls::*,HiDpi::*,Input::KeyboardAndMouse::*,WindowsAndMessaging::*,Shell::{SetWindowSubclass,DefSubclassProc}}};
const NAV:i32=100;
const STARTUP:i32=101;
const ITEMS:i32=102;
const UP:i32=103;
const DOWN:i32=104;
const RESTORE:i32=105;
const CONTACT:i32=106;
const CONFIRM:i32=107;
const PROJECT:&str="https://github.com/Spleeen/Tars";
pub const HELP:usize=9;
pub const MEMORY_PAGE:usize=10;
pub const ABOUT:usize=11;
const RULE_SAVE:i32=108;
const RULE_REMOVE:i32=109;
const RULE_NEW:i32=110;
const RULE_BACK:i32=111;
const RULE_PREV:i32=112;
const RULE_NEXT:i32=113;
const TEST_ALERT:i32=115;
const NOTIFICATIONS:i32=116;
const RULE_DROP:i32=117;
const RULE_FIRST:i32=120;
const RULE_PRESET:i32=140;
const LOCATION_LINK:i32=150;
const CITY_EDIT:i32=151;
const CITY_ADD:i32=152;
const CITY_FIRST:i32=160;
const CITY_REMOVE:i32=170;
const LOCATE:u32=WM_APP+52;
const DROP_CITY:u32=WM_APP+53;
const BIN:i32=180;
const SUGGESTIONS:[Rule;4]=[
    Rule{metric:1,level:90,seconds:60},
    Rule{metric:2,level:85,seconds:60},
    Rule{metric:4,level:90,seconds:120},
    Rule{metric:3,level:95,seconds:45},
];
const REFRESH:u32=WM_APP+28;
const HIT:u32=WM_APP+29;
const FORM:u32=WM_APP+30;
const MIN_W:i32=660;
const MIN_H:i32=540;
const STYLE:u32=WS_CAPTION|WS_SYSMENU|WS_MINIMIZEBOX|WS_THICKFRAME|WS_CLIPCHILDREN;
const WM_LEAVE:u32=0x2a3;
#[derive(Clone,Copy)]
struct Bounds{x:i32,y:i32,w:i32,h:i32}
struct Combo{key:Key,values:Vec<i32>,names:Vec<String>}
enum Kind{Details,DropZone,AlertRow(Rule,bool),City,Cities,Coordinate(Key,i32),Label,Hint,Nav,Title,Heading,Button,Check(Key),Login,Choice(Combo),List,Logo}
struct Control{win:HWND,id:i32,kind:Kind,pos:Bounds}
struct Fonts{normal:HFONT,small:HFONT,title:HFONT,bold:HFONT}
impl Fonts{
    fn new(dpi:u32)->Self{
        let font=|h,b|unsafe{CreateFontW(-px(h,dpi),0,0,0,b,0,0,0,DEFAULT_CHARSET as u32,OUT_DEFAULT_PRECIS as u32,CLIP_DEFAULT_PRECIS as u32,CLEARTYPE_QUALITY as u32,0,wide("Segoe UI").as_ptr())};
        Self{normal:font(14,400),small:font(13,400),title:font(24,600),bold:font(14,600)}
    }
}
impl Drop for Fonts{fn drop(&mut self){for h in [self.normal,self.small,self.title,self.bold]{if !h.is_null(){unsafe{DeleteObject(h);}}}}}
struct Paint{c:Theme,bg:HBRUSH,side:HBRUSH,fonts:Fonts}
impl Paint{
    fn new(p:&Prefs,dpi:u32)->Self{unsafe{
        let c=Theme::new(p,p.dark(true));
        Self{bg:CreateSolidBrush(rgb(c.card)),side:CreateSolidBrush(rgb(c.bg)),c,fonts:Fonts::new(dpi)}
    }}
}
impl Drop for Paint{fn drop(&mut self){unsafe{DeleteObject(self.bg);DeleteObject(self.side);}}}
struct Dialog{
    surfaces:RefCell<Vec<std::rc::Rc<Surface>>>,
    hwnd:HWND,owner:HWND,page:usize,dpi:u32,paint:Paint,
    saved:Prefs,draft:Prefs,login:bool,saved_login:bool,
    controls:Vec<Control>,drives:Vec<(usize,String)>,selected:usize,hot:Option<usize>,icon:HICON,
    city_input:String,located:bool,locating:Option<std::sync::mpsc::Receiver<Option<[i32;2]>>>,
    position:Option<[i32;2]>,editing:bool,first_rule:usize,id:i32,y:i32,testing:bool,width:i32,height:i32,
}
thread_local!{static DIALOG:RefCell<Option<Dialog>>=const{RefCell::new(None)};}
fn change<T:Default>(f:impl FnOnce(&mut Dialog)->T)->T{
    DIALOG.with(|s|s.try_borrow_mut().ok().and_then(|mut d|d.as_mut().map(f)).unwrap_or_default())
}
pub fn synchronize_bar(p:Prefs){
    change(|d|{
        d.collect();
        d.draft.hidden=p.hidden;d.saved.hidden=p.hidden;
        d.draft.tiles=p.tiles;d.saved.tiles=p.tiles;
        for k in [Visible,GpuOrder,CityIndex]{if d.draft[k]==d.saved[k]{d.draft[k]=p[k];}d.saved[k]=p[k];}
        if d.draft.order==d.saved.order{d.draft.order=p.order;}
        if d.draft[Offset]==d.saved[Offset]{d.draft[Offset]=p[Offset];}
        d.saved.order=p.order;d.saved[Offset]=p[Offset];
        if d.page==1{d.render();}
    });
}
pub fn auto_position(position:Option<[i32;2]>){
    change(|d|{d.position=position;if d.page==8&&!d.draft.on(Manual){d.weather_fields();}});
}
pub fn window()->HWND{change(|d|d.hwnd)}
fn entry(p:&Prefs,i:usize)->(&'static str,&'static str){
    match i{
        0=>("\u{e713}",p.t("Général","General")),1=>("\u{e9d9}",p.t("Indicateurs","Indicators")),
        2=>("\u{e950}","CPU"),3=>("\u{e7f4}","GPU"),
        4=>("\u{e839}",p.t("Réseau","Network")),5=>("\u{eda2}",p.t("Disques","Disks")),
        6=>("\u{ea8f}",p.t("Alertes","Alerts")),7=>("\u{e9d9}",p.name(SENSOR)),
        8=>("\u{e706}",p.t("Météo et ciel","Weather & sky")),HELP=>("\u{e8a9}",p.name(ALL)),
        MEMORY_PAGE=>("\u{e950}",p.name(RAM)),
        _=>("\u{e946}",p.t("À propos","About")),
    }
}
fn wnd(h:HWND,msg:u32,w:usize,l:isize)->isize{unsafe{SendMessageW(h,msg,w,l)}}
fn post(h:HWND,msg:u32,w:usize,l:isize){unsafe{PostMessageW(h,msg,w,l);}}
impl Dialog{
    fn clear(&mut self){
        for c in self.controls.drain(..){unsafe{DestroyWindow(c.win);}}
        if !self.icon.is_null(){unsafe{DestroyIcon(self.icon);}self.icon=null_mut();}
        self.id=500;self.y=76;self.hot=None;
    }
    fn inner(&self)->i32{self.width-236}
    fn add(&mut self,cls:&str,caption:&str,kind:Kind,id:i32,x:i32,y:i32,w:i32,h:i32,style:u32)->HWND{
        let id=if id==0{self.id+=1;self.id}else{id};
        let dpi=self.dpi;let fonts=&self.paint.fonts;
        let font=match kind{Kind::Title=>fonts.title,Kind::Heading=>fonts.bold,Kind::Hint=>fonts.small,_=>fonts.normal};
        let win=unsafe{CreateWindowExW(0,wide(cls).as_ptr(),wide(caption).as_ptr(),WS_CHILD|WS_VISIBLE|style,
            px(x,dpi),px(y,dpi),px(w,dpi),px(h,dpi),self.hwnd,id as usize as HMENU,instance(),null())};
        if win.is_null(){return win}
        wnd(win,WM_SETFONT,font as usize,0);
        if matches!(kind,Kind::Choice(_)|Kind::List|Kind::Button|Kind::Check(_)|Kind::Login){theme(win,self.paint.c.dark);}
        if matches!(kind,Kind::List|Kind::Nav|Kind::City|Kind::AlertRow(..)|Kind::Button|Kind::Check(_)|Kind::Login|Kind::Choice(_)){
            unsafe{SetWindowSubclass(win,Some(track_control),id as usize,0);}
        }
        self.controls.push(Control{win,id,kind,pos:Bounds{x,y,w,h}});
        win
    }
    fn label(&mut self,name:&str,x:i32,y:i32,w:i32,h:i32,k:Kind){
        let style=if matches!(k,Kind::Label)||self.page==8&&matches!(k,Kind::Heading){0x2280}else{0x2080};
        self.add("Static",name,k,0,x,y,w,h,style);
    }
    fn heading(&mut self,s:&str){self.label(s,212,self.y,self.inner(),23,Kind::Heading);self.y+=28;}
    fn hint(&mut self,s:&str,lines:i32){self.y+=7;let h=lines*19+3;self.label(s,212,self.y,self.inner(),h,Kind::Hint);self.y+=h+7;}
    fn button(&mut self,s:&str,id:i32,x:i32,y:i32,w:i32){
        self.add("Button",s,Kind::Button,id,x,y,w,34,WS_TABSTOP|BS_OWNERDRAW as u32);
    }
    fn check(&mut self,s:&str,k:Key){
        let enabled=self.draft.on(k);
        let b=self.add("Button",s,Kind::Check(k),0,208,self.y,self.inner()+4,32,WS_TABSTOP|BS_AUTOCHECKBOX as u32);
        wnd(b,BM_SETCHECK,enabled as usize,0);self.y+=35;
    }
    fn combo(&mut self,s:&str,k:Key,names:&[&str],values:&[i32]){
        let list=names.iter().map(|s|s.to_string()).collect::<Vec<_>>();
        let vals=if values.is_empty(){(0..names.len()as i32).collect()}else{values.to_vec()};
        self.choice(s,k,list,vals)
    }
    fn choice(&mut self,s:&str,k:Key,names:Vec<String>,values:Vec<i32>){
        let field=(self.inner()/2).clamp(210,280);
        let space=self.inner()-field;
        self.label(s,212,self.y,space-6,30,Kind::Label);
        let selected=values.iter().position(|v|*v==self.draft[k]).unwrap_or(0);
        let combo=Combo{key:k,names,values};
        let b=self.add("ComboBox","",Kind::Choice(combo),0,212+space,self.y,field,322,WS_TABSTOP|WS_VSCROLL|(CBS_DROPDOWNLIST|CBS_HASSTRINGS|CBS_OWNERDRAWFIXED)as u32);
        if let Kind::Choice(c)=&self.controls.last().unwrap().kind{
            for item in &c.names{wnd(b,CB_ADDSTRING,0,wide(item).as_ptr()as isize);}
        }
        wnd(b,CB_SETITEMHEIGHT,usize::MAX,px(26,self.dpi)as isize);
        wnd(b,CB_SETITEMHEIGHT,0,px(30,self.dpi)as isize);
        wnd(b,CB_SETCURSEL,selected,0);
        if !self.paint.c.high{unsafe{
            let mut info=COMBOBOXINFO{cbSize:std::mem::size_of::<COMBOBOXINFO>()as u32,..Default::default()};
            if GetComboBoxInfo(b,&mut info)!=0{
                plain_outline(info.hwndList);
                SetWindowSubclass(info.hwndList,Some(combo_edge),1,rgb(self.paint.c.blue)as usize);
            }
        }}
        self.y+=44;
    }
    fn alert_row(&mut self,rule:Rule,id:i32,suggestion:bool){
        let caption=rule.name(&self.draft);
        self.add("Button",&caption,Kind::AlertRow(rule,suggestion),id,212,self.y,self.inner(),39,WS_TABSTOP|BS_OWNERDRAW as u32);
        self.y+=43;
    }
    fn coordinates(&mut self){
        let step=(self.inner()+12)/2;
        for (i,key,label,n) in [(0,Latitude,"Latitude",900),(1,Longitude,"Longitude",1800)]{
            let x=212+i*step;
            self.label(label,x,self.y,86,32,Kind::Label);
            let edit=self.add("Edit","",Kind::Coordinate(key,n),0,x+92,self.y+6,step-110,20,WS_TABSTOP|ES_AUTOHSCROLL as u32|ES_CENTER as u32);
            theme(edit,self.paint.c.dark);wnd(edit,EM_SETLIMITTEXT,9,0);
        }
        self.y+=41;
    }
    fn weather_fields(&self){
        let enabled=self.draft.on(Location);
        for c in &self.controls{
            if c.id==LOCATION_LINK{
                let label=if self.locating.is_some(){self.draft.t("Localisation…","Locating…")}
                    else if crate::online::location_disabled(){self.draft.t("Activer la localisation →","Enable location →")}
                    else if self.position.is_some()&&crate::online::automatic(&self.draft){self.draft.t("Actualiser ma position","Refresh my location")}
                    else{self.draft.t("Ma position","My location")};
                unsafe{SetWindowTextW(c.win,wide(label).as_ptr());EnableWindow(c.win,(enabled&&self.locating.is_none())as i32);}
                continue;
            }
            let on=match c.kind{
                Kind::City|Kind::Button if (152..=174).contains(&c.id)=>enabled,
                Kind::Coordinate(..)=>enabled&&self.draft.on(Manual),
                Kind::Cities|Kind::Check(Manual|ShowWind|ShowUv|RainNotice)=>enabled,
                _=>continue
            };
            unsafe{EnableWindow(c.win,on as i32);}
            if let Kind::Coordinate(k,_)=c.kind{
                let guessed=self.position.map(|pt|pt[usize::from(k==Longitude)]);
                let coord=if self.draft.on(Manual){
                    Some(if self.draft[Latitude]==0&&self.draft[Longitude]==0{guessed.unwrap_or(0)}else{self.draft[k]})
                }else if self.draft.city().is_some(){None}else{guessed};
                let value=coord.map(|v|format!("{:.1}",v as f64/10.)).unwrap_or_else(||if self.locating.is_some(){"…"}else if self.located&&self.draft.city().is_none(){self.draft.t("Indisponible","Unavailable")}else{"—"}.into());
                let localized=if self.draft.on(Language){value}else{value.replace('.',",")};
                unsafe{SetWindowTextW(c.win,wide(&localized).as_ptr());}
            }

        }
    }
    fn modules(&self)->Vec<usize>{self.draft.order.into_iter().filter(|&m|m!=CLOCK&&(self.page!=HELP||m!=ALL)).collect()}
    fn list(&mut self,modules:bool,ht:i32){
        let b=self.add("SysListView32","",Kind::List,ITEMS,212,self.y,self.inner(),ht,WS_TABSTOP|WS_VSCROLL|LVS_REPORT|LVS_NOCOLUMNHEADER|LVS_SINGLESEL|LVS_SHOWSELALWAYS|LVS_NOSORTHEADER);
        let c=self.paint.c;
        for(msg,color)in [(LVM_SETBKCOLOR,c.bg),(LVM_SETTEXTBKCOLOR,c.bg),(LVM_SETTEXTCOLOR,c.ink)]{
            wnd(b,msg,0,rgb(color)as isize);
        }
        wnd(b,LVM_SETEXTENDEDLISTVIEWSTYLE,0,(LVS_EX_DOUBLEBUFFER|LVS_EX_CHECKBOXES|LVS_EX_FULLROWSELECT|LVS_EX_LABELTIP)as isize);
        let col=LVCOLUMNW{mask:LVCF_WIDTH,cx:px(self.inner()-1,self.dpi),..Default::default()};
        wnd(b,LVM_INSERTCOLUMNW,0,&col as *const _ as isize);
        let p=&self.draft;
        let n=if modules{self.modules().len()}else{self.drives.len()};
        for i in 0..n{
            let (label,on)=if modules{{let m=self.modules()[i];(p.name(m),if self.page==HELP{p[Combined]&(1<<m)!=0}else{p.has(m)})}}else{(self.drives[i].1.as_str(),p[Excluded]&(1<<self.drives[i].0)==0)};
            let mut name=wide(label);
            let item=LVITEMW{mask:LVIF_TEXT,iItem:i as i32,pszText:name.as_mut_ptr(),..Default::default()};
            wnd(b,LVM_INSERTITEMW,0,&item as *const _ as isize);
            let state=if i==self.selected{LVIS_SELECTED|LVIS_FOCUSED}else{0};
            let it=LVITEMW{stateMask:LVIS_STATEIMAGEMASK|LVIS_SELECTED|LVIS_FOCUSED,state:state|if on{8192}else{4096},..Default::default()};
            wnd(b,LVM_SETITEMSTATE,i,&it as *const _ as isize);
        }
        wnd(b,LVM_SETCOLUMNWIDTH,0,client(b).right as isize);
        if self.selected<n{wnd(b,LVM_ENSUREVISIBLE,self.selected,0);}
        self.y+=ht+12;
    }
    fn collect(&mut self){
        for c in &self.controls{
            match &c.kind{
                Kind::Check(k)=>self.draft[*k]=i32::from(wnd(c.win,BM_GETCHECK,0,0)==1),
                Kind::Cities=>self.city_input=text(c.win),
                Kind::Coordinate(key,max)=>{
                    if !self.draft.on(Manual)||!self.draft.on(Location){continue;}
                    let mut buf=[0u16;16];let n=unsafe{GetWindowTextW(c.win,buf.as_mut_ptr(),16)}as usize;
                    let val=String::from_utf16_lossy(&buf[..n]).trim().replace(',',".").parse::<f64>().ok();
                    self.draft[*key]=val.filter(|v|v.is_finite()&&v.abs()*10.<=*max as f64).map_or(i32::MAX,|v|(v*10.).round()as i32);
                }
                Kind::Login=>self.login=wnd(c.win,BM_GETCHECK,0,0)==1,
                Kind::Choice(combo)=>{
                    let sel=wnd(c.win,CB_GETCURSEL,0,0)as usize;
                    if let Some(&v)=combo.values.get(sel){self.draft[combo.key]=v;}
                }
                Kind::List=>{
                    let ids=self.modules();let n=if matches!(self.page,1|HELP){ids.len()}else{self.drives.len()};
                    for i in 0..n{
                        let state=wnd(c.win,LVM_GETITEMSTATE,i,(LVIS_STATEIMAGEMASK|LVIS_SELECTED)as isize)as u32;
                        let on=state&LVIS_STATEIMAGEMASK==8192;
                        if state&LVIS_SELECTED!=0{self.selected=i;}
                        if matches!(self.page,1|HELP){
                            let key=if self.page==HELP{Combined}else{Visible};let bit=1<<ids[i];
                            if on{self.draft[key]|=bit;}else{self.draft[key]&=!bit;}
                        }else{
                            let bit=1<<self.drives[i].0;
                            if on{self.draft[Excluded]&=!bit;}else{self.draft[Excluded]|=bit;}
                        }
                    }
                }
                _=>{}
            }
        }
    }
    fn resize(&mut self,width:i32,height:i32)->bool{
        
        if self.controls.is_empty(){return false;}
        let (dx,dy)=(width-self.width,height-self.height);
        let field=(self.inner()/2).clamp(210,280);
        let field_delta=((width-236)/2).clamp(210,280)-field;
        let old=self.width;
        let mut batch=unsafe{BeginDeferWindowPos(self.controls.len()as i32)};
        for control in &mut self.controls{
            if batch.is_null(){return false;}
            let r=&mut control.pos;let prev=*r;
            match control.id{
                BIN=>{r.y+=dy;r.w+=dx;}
                _ if self.page==8&&r.x>=208&&prev.y>=self.height-95&&matches!(control.kind,Kind::Hint)=>{r.y+=dy;r.w+=dx;}
                _ if self.page==8&&matches!(control.kind,Kind::Check(RainNotice|ShowWind|ShowUv))=>{
                    let (i,x,w)=match control.kind{Kind::Check(RainNotice)=>(0,208,167),Kind::Check(ShowWind)=>(1,375,168),_=>(2,543,90)};
                    r.x=x+(width-660)*i/3;r.w=w+(width-660)/3;
                }
                _ if self.page==8&&matches!(control.kind,Kind::Coordinate(..))=>{
                    let step=(width-224)/2;r.x=304+if matches!(control.kind,Kind::Coordinate(Longitude,_)){step}else{0};r.w=step-110;
                }
                _ if self.page==8&&r.x>400&&matches!(control.kind,Kind::Label)=>{r.x=212+(width-224)/2;}
                CITY_ADD|170..=174=>r.x+=dx,
                CITY_EDIT|LOCATION_LINK|160..=164=>r.w+=dx,
                RULE_REMOVE=>r.y+=dy,
                _ if matches!(control.kind,Kind::Logo)=>r.x=212+(width-236-76)/2,
                TEST_ALERT|NOTIFICATIONS|RULE_NEW|RULE_PREV|RULE_NEXT=>r.x+=dx,
                CONFIRM|IDOK|IDCANCEL|RULE_BACK|RULE_SAVE=>{r.x+=dx;r.y+=dy;}
                RESTORE=>r.x+=dx,
                _ if r.x==20=>r.y+=dy,
                _ if matches!(control.kind,Kind::Choice(_)|Kind::Coordinate(..)|Kind::Cities)=>{r.x+=dx-field_delta;r.w+=field_delta;}
                _ if r.x==212&&r.w==old-236-field-6=>r.w+=dx-field_delta,
                _ if r.x>=208&&r.x+r.w==old-24=>r.w+=dx,
                _ if r.x==316&&r.w==old-348=>r.w+=dx,
                _=>continue
            }
            if self.editing&&self.page==6&&prev.x>=200&&prev.y<self.height-54{r.y+=(height/2)-(self.height/2);}
            if r.x==prev.x&&r.y==prev.y&&r.w==prev.w{continue;}
            let px=|v|crate::draw::px(v,self.dpi);
            batch=unsafe{DeferWindowPos(batch,control.win,null_mut(),px(r.x),px(r.y),px(r.w),px(r.h),SWP_NOACTIVATE|SWP_NOZORDER|SWP_NOOWNERZORDER)};
        }
        if batch.is_null()||unsafe{EndDeferWindowPos(batch)}==0{return false;}
        self.width=width;self.height=height;
        if let Some(list)=self.controls.iter().find(|c|matches!(c.kind,Kind::List)){
            wnd(list.win,LVM_SETCOLUMNWIDTH,0,client(list.win).right as isize);
        }
        true
    }
    fn render(&mut self){
        let p=self.draft;let t=|a,b|p.t(a,b);
        let hwnd=self.hwnd;
        let onscreen=unsafe{IsWindowVisible(hwnd)!=0};
        if onscreen{wnd(hwnd,WM_SETREDRAW,0,0);}
        self.clear();
        let dark=self.draft.dark(true);
        if dark!=self.paint.c.dark||self.paint.c.blue!=Theme::new(&self.draft,dark).blue{self.paint=Paint::new(&self.draft,self.dpi);}
        frame(hwnd,dark,false);
        unsafe{SetWindowTextW(hwnd,wide(t("Réglages de Tars","Tars Settings")).as_ptr());}
        let nav=self.add("ListBox","",Kind::Nav,NAV,10,16,166,418,WS_TABSTOP|(LBS_NOTIFY|LBS_NOINTEGRALHEIGHT|LBS_OWNERDRAWFIXED|LBS_HASSTRINGS)as u32);
        wnd(nav,LB_SETITEMHEIGHT,0,px(34,self.dpi)as isize);
        for j in 0..=ABOUT{wnd(nav,LB_ADDSTRING,0,wide(entry(&p,j).1).as_ptr()as isize);}
        wnd(nav,LB_SETCURSEL,self.page,0);
        if !self.editing&&self.page!=ABOUT{self.label(entry(&p,self.page).1,212,21,if self.page==6{self.inner()-308}else{self.inner()},40,Kind::Title);}
        self.form();
        self.label(&format!("Version {VERSION}"),20,self.height-40,156,24,Kind::Hint);
        if !self.editing{
        self.button(t("Annuler","Cancel"),IDCANCEL,self.width-338,self.height-54,98);
        self.button(t("Enregistrer","Save"),IDOK,self.width-232,self.height-54,116);
        self.button("OK",CONFIRM,self.width-108,self.height-54,84);
        }
        if onscreen{wnd(hwnd,WM_SETREDRAW,1,0);}
        unsafe{RedrawWindow(hwnd,null(),null_mut(),RDW_INVALIDATE|RDW_ERASE|RDW_ALLCHILDREN);}
    }
}
include!("options.rs");
include!("settings_checks.rs");
thread_local!{static REORDER:std::cell::Cell<Option<(usize,usize)>>=const{std::cell::Cell::new(None)};}
thread_local!{
    static HOVER:std::cell::Cell<HWND>=const{std::cell::Cell::new(null_mut())};
    static DRAG_RULE:std::cell::Cell<Option<(usize,usize)>>=const{std::cell::Cell::new(None)};
}
const DROP_RULE:u32=WM_APP+48;
const DROP_ROW:u32=WM_APP+47;
fn move_indicator(p:&mut Prefs,from:usize,to:usize){
    if from>=COUNT-1||to>=COUNT-1{return;}
    if from<to{p.order[from..=to].rotate_left(1);}else{p.order[to..=from].rotate_right(1);}
}
// A non-interactive snapshot follows the pointer. The source control keeps capture.
#[derive(Clone,Copy,Default)]
struct Lift{origin:POINT,offset:POINT,window:HWND,moved:bool}
thread_local!{static LIFT:std::cell::Cell<Lift>=Default::default();}
unsafe fn lift_start(source:HWND,pt:POINT,top:i32){
    lift_stop();
    LIFT.with(|v|v.set(Lift{origin:pt,offset:POINT{x:pt.x,y:pt.y-top},..Default::default()}));
    SetCapture(source);
}
unsafe fn lift_stop(){
    let old=LIFT.with(|v|v.take());
    if !old.window.is_null(){DestroyWindow(old.window);}
}
unsafe fn lift_move(source:HWND,pt:POINT,row:Option<usize>){
    let mut op=LIFT.with(|v|v.get());
    if !op.moved&&(pt.x-op.origin.x).abs().max((pt.y-op.origin.y).abs())<4{return;}
    // Constrain the preview to the column and leave the insertion edge visible.
    let dy=(pt.y-op.origin.y).signum();
    let mut pos=POINT{x:(pt.x-op.offset.x).clamp(-8,8),y:pt.y-op.offset.y-dy*5};
    ClientToScreen(source,&mut pos);
    if !op.moved{
        op.moved=true;
        if change(|d|d.testing){LIFT.with(|v|v.set(op));return;}
        let mut r=client(source);
        if let Some(idx)=row{
            r.left=LVIR_BOUNDS as i32;
            if wnd(source,LVM_GETITEMRECT,idx,&mut r as *mut _ as isize)==0{return;}
            r.right=client(source).right;
        }
        let size=SIZE{cx:r.right,cy:r.bottom-r.top};
        let dc=GetDC(source);let mem=CreateCompatibleDC(dc);
        let bitmap=CreateCompatibleBitmap(dc,size.cx,size.cy);
        if !dc.is_null()&&!mem.is_null()&&!bitmap.is_null(){
            let old=SelectObject(mem,bitmap);
            if BitBlt(mem,0,0,size.cx,size.cy,dc,0,r.top,SRCCOPY)!=0{
                let brush=CreateSolidBrush(rgb(change(|d|d.paint.c.blue)));
                FrameRect(mem,&RECT{left:0,top:0,right:size.cx,bottom:size.cy},brush);DeleteObject(brush);
                let win=CreateWindowExW(WS_EX_LAYERED|WS_EX_NOACTIVATE|WS_EX_TRANSPARENT|WS_EX_TOOLWINDOW,
                    wide("Static").as_ptr(),null(),WS_POPUP,pos.x,pos.y,size.cx,size.cy,GetParent(source),null_mut(),instance(),null());
                if !win.is_null(){
                    let blend=BLENDFUNCTION{BlendOp:0,BlendFlags:0,SourceConstantAlpha:247,AlphaFormat:0};
                    if UpdateLayeredWindow(win,null_mut(),&pos,&size,mem,&POINT::default(),0,&blend,ULW_ALPHA)!=0{
                        op.window=win;ShowWindow(win,SW_SHOWNOACTIVATE);
                    }else{DestroyWindow(win);}
                }
            }
            SelectObject(mem,old);
        }
        if !bitmap.is_null(){DeleteObject(bitmap);}if !mem.is_null(){DeleteDC(mem);}ReleaseDC(source,dc);
        LIFT.with(|v|v.set(op));
    }else if !op.window.is_null(){
        SetWindowPos(op.window,null_mut(),pos.x,pos.y,0,0,SWP_NOSIZE|SWP_NOACTIVATE|SWP_NOZORDER);
    }
    SetCursor(LoadCursorW(null_mut(),IDC_HAND));
}
fn draw_insert(s:&Surface,c:&Theme,id:i32,w:f32,h:f32){
    if let Some((src,dst))=DRAG_RULE.with(|v|v.get()){
        if src!=dst&&id as usize==dst{s.fill(1.,if src<dst{h-3.}else{0.},w-2.,3.,c.blue,1.5);}
    }
}
unsafe extern "system" fn combo_edge(h:HWND,msg:u32,w:usize,l:isize,_:usize,color:usize)->isize{
    let result=DefSubclassProc(h,msg,w,l);
    if msg==WM_NCPAINT{
        let mut r=RECT::default();GetWindowRect(h,&mut r);OffsetRect(&mut r,-r.left,-r.top);
        let dc=GetWindowDC(h);let brush=CreateSolidBrush(color as u32);
        FrameRect(dc,&r,brush);DeleteObject(brush);ReleaseDC(h,dc);
    }
    result
}
unsafe extern "system" fn track_control(hwnd:HWND,msg:u32,w:usize,l:isize,id:usize,_:usize)->isize{
    if matches!(msg,WM_PAINT|WM_PRINTCLIENT|WM_PRINT)&&id>500{
        let drawn=change(|d|{
            let Some(ctrl)=d.controls.iter().find(|c|c.win==hwnd)else{return false;};
            let Kind::Choice(ref opt)=ctrl.kind else{return false;};
            let r=client(hwnd);
            let Some(s)=d.surface(r.right,r.bottom)else{return false;};
            let w2=s.width as f32/s.scale;let h=s.height as f32/s.scale;
            let c=d.paint.c;
            let mut pt=pointer();ScreenToClient(hwnd,&mut pt);
            let hot=pt.x>=0&&pt.y>=0&&pt.x<r.right&&pt.y<r.bottom;
            let expanded=wnd(hwnd,CB_GETDROPPEDSTATE,0,0)!=0;
            let focused=GetFocus()==hwnd;
            let idx=wnd(hwnd,CB_GETCURSEL,0,0)as usize;
            let value=opt.names.get(idx).map(String::as_str).unwrap_or("");
            s.begin(c.card);
            s.fill(0.,0.,w2,h,mix(c.bg,c.ink,if expanded{12}else if hot{6}else{0}),4.);
            s.stroke(0.,0.,w2,h,if expanded||focused||hot{c.blue}else{mix(c.card,c.blue,32)},4.,if focused{1.7}else{1.});
            s.label(value,12.,0.,w2-40.,h,c.ink,13.5,Left,false);
            s.icon("\u{e70d}",w2-30.,0.,24.,h,c.ink,11.);
            if !s.finish(){return false;}
            if msg==WM_PAINT{
                let mut ps=PAINTSTRUCT::default();let dc=BeginPaint(hwnd,&mut ps);s.blit(dc,0,0);EndPaint(hwnd,&ps);
            }else{s.blit(w as HDC,0,0);}
            true
        });
        if drawn{return 0;}
    }
    if matches!(id,120..=131|140..=143|160..=164){
        let city=(160..=164).contains(&id);
        let parent=GetParent(hwnd);
        if msg==WM_LBUTTONDOWN{
            SetFocus(hwnd);lift_start(hwnd,xy(l),0);DRAG_RULE.with(|v|v.set(Some((id,id))));redraw(hwnd);return 0;
        }
        if msg==WM_SETCURSOR{SetCursor(LoadCursorW(null_mut(),IDC_HAND));return 1;}
        if msg==WM_KEYDOWN&&w==VK_ESCAPE as usize&&GetCapture()==hwnd{ReleaseCapture();return 0;}
        if msg==WM_KEYDOWN&&GetKeyState(VK_CONTROL as i32)<0&&matches!(w as u16,VK_UP|VK_DOWN){
            let to=if w==VK_UP as usize{id as isize-1}else{id as isize+1};
            if city{if (160..=164).contains(&to){post(parent,DROP_CITY,id-160,to-160);}}
            else if id<140{post(parent,DROP_RULE,id,to);}return 0;
        }
        if matches!(msg,WM_CANCELMODE|WM_DESTROY|WM_CAPTURECHANGED){
            if let Some((from,to))=DRAG_RULE.with(|v|v.take()){lift_stop();if to!=from&&!ctrl(parent,to as i32).is_null(){redraw(ctrl(parent,to as i32));}}
        }
        if matches!(msg,WM_MOUSEMOVE|WM_LBUTTONUP){
            if let Some((from,old))=DRAG_RULE.with(|v|v.get()){
                let mut pt=xy(l);if msg==WM_MOUSEMOVE{lift_move(hwnd,pt,None);}ClientToScreen(hwnd,&mut pt);
                let range=if city{160..=164}else{120..=131};
                let mut target=range.clone().chain([RULE_DROP,BIN]).find(|&n|{
                    if city&&n<160||n==BIN&&from>=140{return false;}
                    let b=ctrl(parent,n);let mut rect=RECT::default();
                    !b.is_null()&&GetWindowRect(b,&mut rect)!=0&&PtInRect(&rect,pt)!=0
                }).unwrap_or(from as i32)as usize;
                if target==from{
                    let mut top=RECT::default();
                    for i in range{
                        let b=ctrl(parent,i);if b.is_null(){continue;}
                        if GetWindowRect(b,&mut top)!=0&&pt.x>=top.left&&pt.x<top.right&&pt.y<top.top&&pt.y>=top.top-28{target=i as usize;}
                        break;
                    }
                }
                if msg==WM_LBUTTONUP{
                    let moved=LIFT.with(|v|v.get().moved);lift_stop();DRAG_RULE.with(|v|v.set(None));redraw(ctrl(parent,old as i32));
                    ReleaseCapture();
                    if target!=from{if city{post(parent,DROP_CITY,from-160,target as isize-160);}else{post(parent,DROP_RULE,from,target as isize);}}
                    else if !moved{let mut rect=RECT::default();if GetWindowRect(hwnd,&mut rect)!=0&&PtInRect(&rect,pt)!=0{post(parent,WM_COMMAND,id,0);}}
                    return 0;
                }else if target!=old{
                    DRAG_RULE.with(|v|v.set(Some((from,target))));redraw(ctrl(parent,old as i32));redraw(ctrl(parent,target as i32));
                }
                if from!=target{SetCursor(LoadCursorW(null_mut(),IDC_HAND));}
            }
        }
    }
    if id==ITEMS as usize{
        if msg==WM_LBUTTONDOWN&&change(|d|matches!(d.page,1|HELP)){
            let mut hit=LVHITTESTINFO{pt:xy(l),..Default::default()};
            let from=wnd(hwnd,LVM_HITTEST,0,&mut hit as *mut _ as isize)as usize;
            if from<COUNT-1&&hit.flags&LVHT_ONITEMSTATEICON==0{
                let mut r=RECT::default();wnd(hwnd,LVM_GETITEMRECT,from,&mut r as *mut _ as isize);
                SetFocus(hwnd);
                let item=LVITEMW{stateMask:LVIS_SELECTED|LVIS_FOCUSED,state:LVIS_SELECTED|LVIS_FOCUSED,..Default::default()};
                wnd(hwnd,LVM_SETITEMSTATE,from,&item as *const _ as isize);
                lift_start(hwnd,hit.pt,r.top);REORDER.with(|v|v.set(Some((from,from))));return 0;
            }
        }
        if matches!(msg,WM_CANCELMODE|WM_DESTROY|WM_CAPTURECHANGED|WM_KEYDOWN) || msg==WM_MOUSEMOVE&&w&1==0{
            if REORDER.with(|r|r.take()).is_some(){lift_stop();if GetCapture()==hwnd{ReleaseCapture();}if msg!=WM_DESTROY{redraw(hwnd);}}
        }
        if matches!(msg,WM_MOUSEMOVE|WM_LBUTTONUP){
            if let Some((from,last))=REORDER.with(|r|r.get()){
                let mut hit=LVHITTESTINFO{pt:xy(l),..Default::default()};
                let total=wnd(hwnd,LVM_GETITEMCOUNT,0,0)as usize;
                if msg==WM_MOUSEMOVE{
                    lift_move(hwnd,hit.pt,Some(from));
                    let r=client(hwnd);
                    if hit.pt.y<4||hit.pt.y>r.bottom-4{wnd(hwnd,LVM_SCROLL,0,if hit.pt.y<4{-18}else{18});}
                }
                let mut to=wnd(hwnd,LVM_HITTEST,0,&mut hit as *mut _ as isize)as usize;
                if to>=total&&hit.pt.x>=0&&hit.pt.x<client(hwnd).right&&hit.pt.y>=0&&hit.pt.y<=client(hwnd).bottom{
                    to=if hit.pt.y<4{0}else{total.saturating_sub(1)};
                }
                if msg==WM_LBUTTONUP{
                    REORDER.with(|r|r.set(None));lift_stop();ReleaseCapture();redraw(hwnd);
                    if to<total&&to!=from{post(GetParent(hwnd),DROP_ROW,from,to as isize);}
                }else if to!=last{
                    REORDER.with(|r|r.set(Some((from,to))));redraw(hwnd);
                }
                return 0;
            }
        }
    }
    if msg==WM_MOUSEMOVE{
        watch(hwnd);
        if HOVER.with(|v|v.replace(hwnd)!=hwnd){redraw(hwnd);}
        if id==NAV as usize{
            let sel=wnd(hwnd,LB_ITEMFROMPOINT,0,l)as usize;
            change(|d|{let v=if sel<=ABOUT{Some(sel)}else{None};if v!=d.hot{d.hot=v;redraw(hwnd);}});
        }
    }else if matches!(msg,WM_SETFOCUS|WM_KILLFOCUS|WM_LBUTTONUP|WM_LBUTTONDOWN){redraw(hwnd);}else if msg==WM_LEAVE{
        HOVER.with(|v|if v.get()==hwnd{v.set(null_mut())});if id==NAV as usize{change(|d|d.hot=None);}
        redraw(hwnd);
    }else if msg==WM_KEYDOWN&&matches!(w as u16,VK_RETURN)&&id==NAV as usize{
        post(GetParent(hwnd),HIT,0,0);return 0;
    }
    DefSubclassProc(hwnd,msg,w,l)
}
impl Dialog{
    // Reuse D2D targets during hover and resize. Never lend a target twice during nested paint.
    fn surface(&self,w:i32,h:i32)->Option<std::rc::Rc<Surface>>{
        let mut list=self.surfaces.try_borrow_mut().ok()?;
        if let Some(i)=list.iter().position(|v|std::rc::Rc::strong_count(v)==1&&!v.resized(w,h,self.dpi)){
            let v=list.remove(i);list.push(v.clone());return Some(v);
        }
        let v=std::rc::Rc::new(Surface::new(w,h,self.dpi,false).ok()?);
        if list.len()>=12{list.remove(0);}
        list.push(v.clone());Some(v)
    }
    fn color(&self,h:HWND,dc:HDC)->isize{unsafe{
        let control=self.controls.iter().find(|c|c.win==h);
        let side=control.is_some_and(|c|c.pos.x<190);
        let c=&self.paint.c;
        if control.is_some_and(|v|matches!(v.kind,Kind::Coordinate(..)|Kind::Cities)){
            SetTextColor(dc,rgb(if IsWindowEnabled(h)!=0{c.ink}else{c.muted}));SetBkColor(dc,rgb(c.bg));
            return self.paint.side as isize;
        }
        let ink=if control.is_some_and(|v|matches!(v.kind,Kind::Hint)){c.muted}else{c.ink};
        SetTextColor(dc,rgb(ink));SetBkColor(dc,rgb(if side{c.bg}else{c.card}));
        SetBkMode(dc,TRANSPARENT as i32);
        if side{self.paint.side as isize}else{self.paint.bg as isize}
    }}
    fn backdrop(&self,dc:HDC){unsafe{
        let mut r=client(self.hwnd);FillRect(dc,&r,self.paint.bg);r.right=px(186,self.dpi);FillRect(dc,&r,self.paint.side);
        for ctrl in self.controls.iter().filter(|v|matches!(v.kind,Kind::Coordinate(..)|Kind::Cities)){
            let pos=&ctrl.pos;let c=self.paint.c;
            if let Some(s)=self.surface(px(pos.w+12,self.dpi),px(32,self.dpi)){
                let w=s.width as f32/s.scale;let focus=GetFocus()==ctrl.win;
                s.begin(c.card);s.fill(0.,0.,w,32.,c.bg,5.);
                s.stroke(0.,0.,w,32.,if focus{c.blue}else{c.line},5.,if focus{1.7}else{1.});
                if s.finish(){s.blit(dc,px(pos.x-6,self.dpi),px(pos.y-6,self.dpi));}
            }
        }
    }}
    fn draw(&self,d:&DRAWITEMSTRUCT){
        let Some(ctrl)=self.controls.iter().find(|v|v.win==d.hwndItem)else{return;};
        let r=d.rcItem;let Some(s)=self.surface(r.right-r.left,r.bottom-r.top)else{return};
        let w=s.width as f32/s.scale;let h=s.height as f32/s.scale;
        let c=&self.paint.c;let selected=d.itemState&ODS_SELECTED!=0;let focus=d.itemState&ODS_FOCUS!=0&&d.itemState&ODS_NOFOCUSRECT==0;
        let disabled=d.itemState&ODS_DISABLED!=0;
        let mut keyboard=focus;
        match &ctrl.kind{
            Kind::Nav=>{
                s.begin(c.bg);
                let idx=d.itemID as usize;if idx<=ABOUT{
                    let active=idx==self.page;let hover=self.hot==Some(idx);
                    if active||hover{
                        s.fill(0.,2.,w,h-4.,if active{mix(c.bg,c.blue,if c.dark{20}else{14})}else{mix(c.bg,c.ink,8)},5.);
                        if active{s.fill(0.,10.,3.,h-20.,c.blue,1.5);}
                    }
                    let (glyph,name)=entry(&self.draft,idx);
                    s.icon(glyph,7.,0.,29.,h,if active{c.blue}else{c.ink},15.);
                    s.label(name,40.,0.,w-43.,h,c.ink,13.5,Left,active);
                }
            }
            Kind::Details=>{
                let t=|a,b|self.draft.t(a,b);
                s.begin(c.card);
                s.fill(0.,0.,w,148.,c.bg,10.);
                s.label("Technologies",16.,8.,w-32.,24.,c.ink,14.,Left,true);
                for (i,(k,v)) in [("Interface","Direct2D + DirectWrite"),(t("Langage","Language"),"Rust 2021"),
                    (t("Prévisions","Forecast"),"Open-Meteo"),(t("Licence du code","Code license"),"GNU GPL v3")].iter().enumerate(){
                    let y=36.+i as f32*26.;
                    s.label(k,16.,y,w*0.43,24.,c.muted,13.,Left,false);
                    s.label(v,w*0.43,y,w*0.57-16.,24.,c.ink,13.,Right,true);
                }
                s.fill(0.,160.,w,56.,c.bg,10.);
                s.label(t("Conception","Designed by"),16.,160.,w*0.45,56.,c.muted,13.,Left,false);
                s.label("Nicolas Richard",w*0.45,160.,w*0.55-16.,56.,c.ink,14.,Right,true);
            }
            Kind::DropZone=>{
                s.begin(c.card);let active=DRAG_RULE.with(|v|v.get().is_some_and(|(_,to)|to==ctrl.id as usize));
                let accent=if ctrl.id==BIN{c.red}else{c.blue};s.fill(0.,0.,w,h,if active{mix(c.bg,accent,22)}else{c.bg},8.);
                s.stroke(0.5,0.5,w-1.,h-1.,if active{accent}else{mix(c.card,c.blue,28)},8.,1.);
                s.label(&text(ctrl.win),6.,0.,w-12.,h,c.muted,13.,Center,false);
            }
            Kind::City=>{
                let active=self.draft[CityIndex]==ctrl.id-CITY_FIRST+1;
                s.begin(c.card);
                s.fill(0.,0.,w,h,if active{mix(c.bg,c.blue,17)}else{c.bg},6.);
                for i in [-2.,2.]{for j in [-5.,0.,5.]{s.dot(17.+i,h/2.+j,1.3,c.muted);}}
                s.label(&text(ctrl.win),34.,0.,w-72.,h,c.ink,13.,Left,true);
                if active{s.icon("\u{e73e}",w-30.,0.,24.,h,c.blue,14.);}
                draw_insert(&s,c,ctrl.id,w,h);
            }
            Kind::AlertRow(rule,suggestion)=>{
                let p=&self.draft;
                let label=match rule.metric{1=>"CPU",2=>p.name(RAM),3=>"GPU",4=>p.t("Espace disque utilisé","Disk space used"),_=>p.t("Connexion perdue","Connection lost")};
                let mut pt=pointer();unsafe{ScreenToClient(ctrl.win,&mut pt);}
                let hot=pt.x>=0&&pt.y>=0&&pt.x<s.width&&pt.y<s.height;
                s.begin(c.card);
                s.fill(0.,0.,w,h,if hot{mix(c.bg,c.blue,12)}else{c.bg},6.);
                draw_insert(&s,c,ctrl.id,w,h);
                if *suggestion{s.icon("\u{e710}",6.,0.,25.,h,c.blue,12.);}else{
                    for i in [-2.,2.]{for j in [-5.,0.,5.]{s.dot(17.+i,h/2.+j,1.3,c.muted);}}
                }
                s.label(label,34.,0.,w-214.,h,c.ink,13.,Left,true);
                let limit=if rule.metric==5{String::new()}else{format!("≥ {} %",rule.level)};
                let time=if rule.seconds%60==0{format!("{} min",rule.seconds/60)}else{format!("{} s",rule.seconds)};
                s.label(&limit,w-178.,0.,66.,h,c.ink,13.,Right,true);
                s.label(&time,w-102.,0.,58.,h,c.muted,13.,Right,false);
                s.icon(if *suggestion{"\u{e76c}"}else{"\u{e70f}"},w-36.,0.,29.,h,c.muted,12.);
            }
            Kind::Button=>{
                s.begin(c.card);
                let primary=matches!(ctrl.id,CONFIRM|RULE_NEW|CITY_ADD|RULE_SAVE);let link=matches!(ctrl.id,CONTACT|LOCATION_LINK);
                let mut pt=pointer();unsafe{ScreenToClient(ctrl.win,&mut pt);}
                let hot=pt.x>=0&&pt.y>=0&&pt.x<s.width&&pt.y<s.height;
                let down=selected||wnd(ctrl.win,BM_GETSTATE,0,0)as u32&BST_PUSHED!=0;
                let base=if primary{c.selected}else if link{c.card}else{c.bg};
                let bg=if down{mix(base,c.ink,18)}else if hot{mix(base,c.ink,8)}else{base};
                s.fill(0.,0.,w,h,bg,4.);
                if !primary&&!link{s.stroke(0.,0.,w,h,c.line,4.,1.);}
                let ink=if disabled{c.muted}else if primary{c.positive}else if link{c.blue}else{c.ink};
                if matches!(ctrl.id,170..=174){s.icon("\u{e711}",0.,0.,w,h,ink,12.);}else if matches!(ctrl.id,RULE_NEW|CITY_ADD){
                    s.fill(w/2.-7.,h/2.-1.,14.,2.,ink,1.);s.fill(w/2.-1.,h/2.-7.,2.,14.,ink,1.);
                }else if ctrl.id==CONTACT{s.label(&text(ctrl.win),0.,0.,w,h,ink,14.,Center,true);}
                else{s.label(&text(ctrl.win),if link{1.}else{5.},0.,w-10.,h,ink,13.5,if link{Left}else{Center},primary);}
            }
            Kind::Choice(opt)=>{
                let field=d.itemState&ODS_COMBOBOXEDIT!=0;
                let idx=d.itemID as usize;
                let name=opt.names.get(idx).map(String::as_str).unwrap_or_default();
                let saved=opt.values.get(idx)==Some(&self.saved[opt.key]);
                let hovering=selected&&!field;
                let bg=if hovering{c.selected}else{c.card};
                s.begin(bg);
                let margin=if field{7.}else{28.};
                let ink=if hovering{c.positive}else{c.ink};
                s.label(name,margin,0.,w-margin-3.,h,ink,13.5,Left,saved&&!field);
                if saved&&!field{s.icon("\u{e73e}",3.,0.,23.,h,ink,12.);}
                if !field{keyboard=false;}
            }
            _=>return,
        }
        if keyboard{s.stroke(1.,1.,w-2.,h-2.,if ctrl.id==CONFIRM{c.positive}else{c.ink},4.,1.5);}
        if s.finish(){s.blit(d.hDC,r.left,r.top);}
    }
    fn check_draw(&self,n:&NMCUSTOMDRAW)->Option<isize>{
        if n.hdr.idFrom==ITEMS as usize&&!self.paint.c.high{
            if n.dwDrawStage==CDDS_PREPAINT{return Some(CDRF_NOTIFYITEMDRAW as isize);}
            if n.dwDrawStage!=CDDS_ITEMPREPAINT{return None;}
            let i=n.dwItemSpec;
            let name=if matches!(self.page,1|HELP){self.draft.name(*self.modules().get(i)?)}else{self.drives.get(i)?.1.as_str()};
            let b=n.hdr.hwndFrom;
            let state=wnd(b,LVM_GETITEMSTATE,i,(LVIS_STATEIMAGEMASK|LVIS_SELECTED|LVIS_FOCUSED)as isize)as u32;
            let c=&self.paint.c;
            let s=self.surface(client(b).right,n.rc.bottom-n.rc.top)?;
            let (w,h)=(s.width as f32/s.scale,s.height as f32/s.scale);
            s.begin(c.bg);
            if state&LVIS_SELECTED!=0{s.fill(0.,0.,w,h,mix(c.bg,c.blue,18),3.);}
            let y=(h-14.)/2.;
            if state&LVIS_STATEIMAGEMASK==8192{
                s.fill(2.,y,14.,14.,c.selected,3.);
                s.icon("\u{e73e}",2.,y,14.,14.,c.positive,10.);
            }else{s.stroke(2.,y,14.,14.,c.muted,3.,1.);}
            s.label(name,23.,0.,w-29.,h,c.ink,13.,Left,false);
            if let Some((src,dst))=REORDER.with(|v|v.get()){
                if i==dst&&src!=dst{s.fill(0.,if src<dst{h-3.}else{0.},w,3.,c.blue,1.);}
            }
            if state&LVIS_FOCUSED!=0&&unsafe{GetFocus()}==b{s.stroke(0.5,0.5,w-1.,h-1.,c.blue,3.,1.);}
            if s.finish(){s.blit(n.hdc,0,n.rc.top);return Some(CDRF_SKIPDEFAULT as isize);}
            return None;
        }
        if n.dwDrawStage!=CDDS_PREPAINT{return None;}
        let ctrl=self.controls.iter().find(|v|v.win==n.hdr.hwndFrom&&matches!(v.kind,Kind::Login|Kind::Check(_)))?;
        let r=client(ctrl.win);
        let s=self.surface(r.right,r.bottom)?;
        let w=s.width as f32/s.scale;let h=s.height as f32/s.scale;
        let c=&self.paint.c;
        let on=wnd(ctrl.win,BM_GETCHECK,0,0)==1;let hot=n.uItemState&CDIS_HOT!=0;
        let pressed=n.uItemState&CDIS_SELECTED!=0;let enabled=unsafe{IsWindowEnabled(ctrl.win)!=0};
        s.begin(c.card);
        if (hot||pressed)&&enabled{s.fill(0.,0.,w,h,mix(c.card,c.ink,if pressed{11}else{5}),4.);}
        let ink=if enabled{c.ink}else{c.muted};
        s.label(&text(ctrl.win),34.,0.,w-39.,h,ink,14.,Left,false);
        if n.uItemState&CDIS_FOCUS!=0&&wnd(ctrl.win,WM_QUERYUISTATE,0,0)as u32&UISF_HIDEFOCUS==0{s.stroke(1.,1.,w-2.,h-2.,c.ink,4.,1.5);}
        if !c.high{
            let x=6.;let top=(h-16.)*0.5;
            if on{
                s.fill(x,top,16.,16.,if enabled{c.selected}else{c.gray},4.);
                s.icon("\u{e73e}",x,top,16.,16.,c.positive,10.5);
            }else{s.stroke(x+0.5,top+0.5,15.,15.,if hot{c.blue}else{c.muted},3.5,1.);}
        }
        if !s.finish(){return None;}
        s.blit(n.hdc,0,0);
        if !c.high{return Some(CDRF_SKIPDEFAULT as isize);}
        // Keep the genuine Windows checkbox glyph, hot state and accessibility role.
        unsafe{
            let theme=OpenThemeData(ctrl.win,wide("Button").as_ptr());
            let state=if !enabled{4}else if pressed{3}else if hot{2}else{1}+if on{4}else{0};
            let mut size=SIZE{cx:px(16,self.dpi),cy:px(16,self.dpi)};
            if theme!=0{GetThemePartSize(theme,n.hdc,3,state,null(),TS_TRUE,&mut size);}
            let left=px(14,self.dpi)-size.cx/2;let top=(r.bottom-size.cy)/2;
            let mut box_rect=RECT{left,top,right:left+size.cx,bottom:top+size.cy};
            if theme!=0{
                DrawThemeBackground(theme,n.hdc,3,state,&box_rect,null());
                CloseThemeData(theme);
            }else{DrawFrameControl(n.hdc,&mut box_rect,DFC_BUTTON,if on{DFCS_BUTTONCHECK|DFCS_CHECKED}else{DFCS_BUTTONCHECK});}
        }
        Some(CDRF_SKIPDEFAULT as isize)
    }
}
fn refresh(page:usize,focus:i32){
    let h=change(|d|{
        d.collect();
        if d.page!=page{d.selected=0;d.editing=false;d.draft[RuleSlot]=0;d.first_rule=0;}
        d.page=page.min(ABOUT);
        d.render();d.hwnd
    });
    if h.is_null(){return;}
    unsafe{
        let control=if focus==0{GetNextDlgTabItem(h,ctrl(h,NAV),0)}else{ctrl(h,focus)};
        if !control.is_null()&&IsWindowVisible(h)!=0{SetFocus(control);}
        redraw(h);
    }
}
fn apply(h:HWND)->bool{
    let Some((mut draft,p,login,old,owner,test))=change(|d|{
        d.collect();Some((d.draft,d.saved,d.login,d.saved_login,d.owner,d.testing))
    })else{return false;};
    if draft.on(Location)&&draft.on(Manual)&&(draft[Latitude].unsigned_abs()>900||draft[Longitude].unsigned_abs()>1800){
        if !test{error(&draft,"Latitude de −90 à 90 et longitude de −180 à 180.","Latitude must be within ±90 and longitude within ±180.");}
        refresh(8,NAV);return false;
    }
    if draft.cities_text().split(';').filter(|s|!s.trim().is_empty()).count()>5||draft.cities_text().len()>=255{
        if !test{error(&draft,"Garde au maximum cinq villes et raccourcis les noms.","Keep up to five cities and shorten the names.");}refresh(8,NAV);return false;
    }
    if draft[Combined]==0{if !test{error(&draft,"Choisis un indicateur pour la vue combinée.","Choose an indicator for the combined view.");}refresh(HELP,ITEMS);return false;}
    if draft[Visible]==0{
        if !test{error(&draft,"Choisis au moins un indicateur.","Choose at least one indicator.");}
        refresh(1,ITEMS);return false;
    }
    draft.sanitize();
    if !test{
        if login!=old&&!install::shortcut(true,login){error(&draft,"Impossible de modifier le lancement à l’ouverture de session.","Couldn’t change the sign-in setting.");return false;}
        if draft!=p&&!draft.save(){
            if login!=old{install::shortcut(true,old);}
            error(&p,"Impossible d’enregistrer les réglages.","Couldn’t save settings.");return false;
        }
    }
    // A successful save becomes the new baseline for Cancel and login changes.
    // Keep the existing controls, scroll position and keyboard focus intact.
    change(|d|{
        d.saved=draft;
        d.draft=draft;
        d.saved_login=login;
    });
    if !test&&draft!=p{post(owner,OPTIONS,0,0);}
    unsafe{
        let button=ctrl(h,IDOK);
        SetWindowTextW(button,wide(draft.t("✓ Enregistré","✓ Saved")).as_ptr());
        SetTimer(h,3,1800,None);redraw(button);
    }
    true
}
fn command(h:HWND,w:usize){
    let (id,how)=(code(w),(w>>16)as u32);
    if id==IDCANCEL{unsafe{DestroyWindow(h);}return;}
    if id==IDOK||id==CONFIRM{
        if change(|d|d.editing){
            command(h,RULE_SAVE as usize);
            if change(|d|d.editing){return;}
        }
        if apply(h)&&id==CONFIRM{unsafe{DestroyWindow(h);}}
        return;
    }
    if id==NOTIFICATIONS{open(h,"ms-settings:notifications");return;}
    if id==TEST_ALERT{
        let p=change(|d|d.draft);
        let caption=match toast(Some(p.t("Les alertes de Tars fonctionnent.","Tars alerts are working."))){
            Ok(ToastState::Ready)=>p.t("Envoyé","Sent"),Ok(ToastState::Disabled)=>p.t("Bloqué","Blocked"),_=>p.t("Échec","Failed")
        };
        unsafe{let b=ctrl(h,TEST_ALERT);SetWindowTextW(b,wide(caption).as_ptr());redraw(b);SetTimer(h,4,3000,None);}
        return;
    }
    if id==LOCATION_LINK{
        if crate::online::location_disabled(){open(h,"ms-settings:privacy-location");return;}
        change(|d|{d.collect();d.draft[Manual]=0;d.draft[CityIndex]=0;d.located=false;d.render();});
        post(h,LOCATE,1,0);return;
    }
    if matches!(id,CITY_ADD|160..=164|170..=174){
        let ok=change(|d|{
            if d.page!=8{return false;}
            d.collect();
            if id==CITY_ADD{
                if !d.draft.add_city(&d.city_input){return false;}
                d.city_input.clear();
            }else if id>=CITY_REMOVE{d.draft.change_city((id-CITY_REMOVE)as usize,None);}
            else{
                let target=id-CITY_FIRST+1;
                d.draft[CityIndex]=if d.draft[CityIndex]==target{0}else{target};
                d.draft[Manual]=0;
            }
            d.render();true
        });
        if !ok&&!change(|d|d.testing){error(&change(|d|d.draft),"Saisis une ville à la fois, sans doublon (5 maximum).","Enter one new city at a time (up to 5).");}
        if id==CITY_ADD{unsafe{let c=ctrl(h,CITY_EDIT);if !c.is_null(){SetFocus(c);}}}
        return;
    }
    if matches!(id,RULE_NEW|RULE_BACK|RULE_PREV|RULE_NEXT|120..=131|140..=143){
        change(|d|{
            if d.page!=6{return;}
            d.collect();
            if id==RULE_BACK{d.editing=false;d.draft[RuleSlot]=0;}
            else if id==RULE_PREV{d.first_rule=d.first_rule.saturating_sub(6);}
            else if id==RULE_NEXT{d.first_rule=6;}
            else{
                let (rule,slot)=if id>=RULE_PRESET{(SUGGESTIONS[(id-RULE_PRESET)as usize],0)}
                    else if id>=RULE_FIRST{(d.draft.rules[(id-RULE_FIRST)as usize],id-RULE_FIRST+1)}
                    else{(SUGGESTIONS[0],0)};
                if !rule.valid(){return;}
                d.draft[RuleSlot]=slot;d.draft[RuleMetric]=rule.metric as i32;
                d.draft[Threshold]=rule.level as i32;d.draft[Duration]=rule.seconds as i32;d.editing=true;
            }
            d.render();
        });
        unsafe{let b=ctrl(h,if change(|d|d.editing){RULE_SAVE}else{RULE_NEW});if !b.is_null(){SetFocus(b);}}
        return;
    }
    if matches!(id,RULE_SAVE|RULE_REMOVE){
        let ok=change(|d|{
            if !d.editing||d.page!=6{return false;}
            d.collect();let p=&mut d.draft;
            let chosen=(p[RuleSlot]as usize).checked_sub(1);
            if id==RULE_REMOVE{
                if let Some(i)=chosen{p.rules[i..].rotate_left(1);p.rules[MAX_RULES-1]=Rule::default();}
            }else{
                let Some(i)=chosen.or_else(||p.rules.iter().position(|v|!v.valid()))else{return false;};
                let rule=Rule{metric:p[RuleMetric]as u8,level:if p[RuleMetric]==5{100}else{p[Threshold]as u8},seconds:p[Duration]as u16};
                if p.rules.iter().enumerate().any(|(j,&r)|j!=i&&r==rule){return false;}
                let i=if chosen.is_none(){p.rules[..=i].rotate_right(1);0}else{i};
                p.rules[i]=rule;d.first_rule=p.rules[..i].iter().filter(|r|r.valid()).count()/6*6;
            }
            p[RuleSlot]=0;p.sync_alert_flags();d.editing=false;d.render();true
        });
        if !ok{error(&change(|d|d.draft),"Alerte déjà ajoutée ou limite atteinte.","Duplicate alert or limit reached.");}
        else{unsafe{SetFocus(ctrl(h,RULE_NEW));}}
        return;
    }
    if how==BN_CLICKED as u32&&id>500{change(|d|if d.page==8{
        let was=d.draft.on(Manual);
        let previous=[d.draft[Latitude],d.draft[Longitude]];
        d.collect();
        if !was&&d.draft.on(Manual){
            d.draft[CityIndex]=0;
            let [lat,lon]=if previous==[0,0]{d.position.unwrap_or(previous)}else{previous};
            d.draft[Latitude]=lat;d.draft[Longitude]=lon;
            for c in &d.controls{if matches!(c.kind,Kind::City){redraw(c.win);}}
        }
        if crate::online::automatic(&d.draft)&&!d.testing&&d.position.is_none(){post(h,LOCATE,0,0);}
        d.weather_fields();
    });unsafe{InvalidateRect(h,null(),0);}}
    if id==NAV&&how==LBN_SELCHANGE as u32{
        let page=wnd(ctrl(h,NAV),LB_GETCURSEL,0,0);
        if (0..=ABOUT as isize).contains(&page){post(h,FORM,page as usize,NAV as isize);}
    }else if id==UP||id==DOWN{
        let changed=change(|d|{
            if d.page!=1{return false;}
            d.collect();
            let from=d.selected;let to=if id==UP{from.saturating_sub(1)}else{(from+1).min(COUNT-2)};
            if from==to{return false;}
            d.draft.order.swap(from,to);d.selected=to;d.render();true
        });
        if changed{unsafe{SetFocus(ctrl(h,ITEMS));}}
    }else if id==RESTORE{
        change(|d|d.draft[Offset]=0);
    }else if id==CONTACT{
        open(h,PROJECT);
    }else if how==CBN_SELCHANGE{
        let (page,changed)=change(|d|{
            let old=d.draft;d.collect();
            if d.page==6&&old[RuleMetric]!=d.draft[RuleMetric]{
                post(h,FORM,6,-1);return (6,false)
            }
            (d.page,old[Appearance]!=d.draft[Appearance]||old[Language]!=d.draft[Language]||old[Accent]!=d.draft[Accent])
        });
        if changed{post(h,FORM,page,id as isize);}
    }
}
unsafe extern "system" fn procedure(hwnd:HWND,msg:u32,w:usize,l:isize)->isize{
    match msg{
        WM_GETMINMAXINFO=>{
            let mut r=RECT{left:0,top:0,right:px(MIN_W,dpi(hwnd)),bottom:px(MIN_H,dpi(hwnd))};
            AdjustWindowRectExForDpi(&mut r,STYLE,0,WS_EX_CONTROLPARENT,dpi(hwnd));
            let m=&mut *(l as *mut MINMAXINFO);m.ptMinTrackSize=POINT{x:r.right-r.left,y:r.bottom-r.top};return 0;
        }
        LOCATE=>{
            change(|d|{
                if d.page!=8||d.testing||!crate::online::automatic(&d.draft)||d.locating.is_some()||w==0&&(d.located||d.position.is_some()){return;}
                d.located=true;d.locating=crate::online::locate_for_weather(&d.draft);
                if d.locating.is_some(){SetTimer(hwnd,8,180,None);}
                d.weather_fields();
            });return 0;
        }
        WM_TIMER if w==8=>{
            change(|d|{
                let result=d.locating.as_ref().map(|rx|rx.try_recv());
                if matches!(result,Some(Err(std::sync::mpsc::TryRecvError::Empty))){return;}
                KillTimer(hwnd,8);d.locating=None;
                if let Some(Ok(pos))=result{d.position=pos;}
                if d.page==8&&!d.draft.on(Manual){d.weather_fields();InvalidateRect(hwnd,null(),0);}
                else if d.page==8{EnableWindow(ctrl(hwnd,LOCATION_LINK),1);SetWindowTextW(ctrl(hwnd,LOCATION_LINK),wide(d.draft.t("Ma position","My location")).as_ptr());}
            });return 0;
        }
        DROP_CITY=>{
            change(|d|if d.page==8&&d.draft.change_city(w,Some(l as usize)){d.collect();d.render();});return 0;
        }
        DROP_RULE=>{
            if l==BIN as isize&&(120..=131).contains(&w){
                change(|d|if d.page==6&&!d.editing&&d.draft.rules[w-120].valid(){
                    d.draft.rules[w-120..].rotate_left(1);d.draft.rules[MAX_RULES-1]=Rule::default();
                    d.draft.sync_alert_flags();d.render();
                });return 0;
            }
            if (140..=143).contains(&w){
                let inserted=change(|d|{
                    if d.page!=6||d.editing||!(l==RULE_DROP as isize||(120..=131).contains(&l)){return None;}
                    let rule=SUGGESTIONS[w-140];let p=&mut d.draft;
                    if p.rules.contains(&rule){return None;}
                    let free=p.rules.iter().position(|v|!v.valid())?;
                    let i=if l==RULE_DROP as isize{0}else{(l as usize-120).min(free)};
                    p.rules[i..=free].rotate_right(1);p.rules[i]=rule;p.sync_alert_flags();
                    d.first_rule=i/6*6;d.render();Some(i)
                });
                if let Some(i)=inserted{SetFocus(ctrl(hwnd,RULE_FIRST+i as i32));}
                return 0;
            }
            if change(|d|{
                if d.page!=6||d.editing||!(120..=131).contains(&w)||!(120..=131).contains(&l){return false;}
                let (a,b)=(w-120,l as usize-120);
                if !d.draft.rules[a].valid()||!d.draft.rules[b].valid(){return false;}
                if a<b{d.draft.rules[a..=b].rotate_left(1);}else{d.draft.rules[b..=a].rotate_right(1);}
                d.first_rule=d.draft.rules[..b].iter().filter(|v|v.valid()).count()/6*6;
                d.render();true
            }){SetFocus(ctrl(hwnd,l as i32));}return 0;
        }
        DROP_ROW=>{
            change(|d|{if matches!(d.page,1|HELP)&&w<d.modules().len()&&(l as usize)<d.modules().len(){
                d.collect();let indices:Vec<_>=d.draft.order.iter().enumerate().filter(|(_,m)|**m!=CLOCK&&(d.page!=HELP||**m!=ALL)).map(|(i,_)|i).collect();
                move_indicator(&mut d.draft,indices[w],indices[l as usize]);d.selected=l as usize;d.render();
            }});return 0;
        }
        WM_COMMAND=>{
            if matches!((w>>16)as u32,EN_SETFOCUS|EN_KILLFOCUS){InvalidateRect(hwnd,null(),0);}
            command(hwnd,w);return 0;
        }
        WM_DRAWITEM=>{
            if l!=0{change(|d|d.draw(&*(l as *const DRAWITEMSTRUCT)));return 1;}
        }
        WM_MEASUREITEM=>{
            if l!=0{let m=&mut*(l as *mut MEASUREITEMSTRUCT);m.itemHeight=px(if m.CtlID==NAV as u32{37}else{30},dpi(hwnd))as u32;return 1;}
        }
        WM_NOTIFY if l!=0=>{
            let n=&*(l as *const NMHDR);
            if n.code==LVN_BEGINDRAG&&n.idFrom==ITEMS as usize{return 0;}
            if n.code==NM_CUSTOMDRAW{
                if let Some(result)=change(|d|d.check_draw(&*(l as *const NMCUSTOMDRAW))){return result;}
            }
        }
        WM_CTLCOLORSTATIC|WM_CTLCOLORBTN|WM_CTLCOLOREDIT|WM_CTLCOLORLISTBOX|WM_CTLCOLORDLG=>{
            let value=change(|d|d.color(l as HWND,w as HDC));if value!=0{return value;}
        }
        WM_ERASEBKGND=>{change(|d|d.backdrop(w as HDC));return 1;}
        WM_PRINTCLIENT=>{change(|d|if !d.testing{d.backdrop(w as HDC);});return 0;}
        WM_PAINT=>{
            let mut ps=PAINTSTRUCT::default();let dc=BeginPaint(hwnd,&mut ps);
            change(|d|d.backdrop(dc));
            EndPaint(hwnd,&ps);return 0;
        }
        WM_DPICHANGED=>{
            let r=*(l as *const RECT);
            change(|d|{d.collect();d.clear();d.dpi=w as u16 as u32;d.paint=Paint::new(&d.draft,d.dpi);});
            set_icons(hwnd,w as u16 as u32,false);
            SetWindowPos(hwnd,null_mut(),r.left,r.top,r.right-r.left,r.bottom-r.top,SWP_NOACTIVATE|SWP_NOZORDER);
            post(hwnd,REFRESH,0,0);return 0;
        }
        WM_SIZE if w!=SIZE_MINIMIZED as usize=>{
            if !window().is_null(){post(hwnd,REFRESH,0,0);}
            return 0;
        }
        WM_EXITSIZEMOVE=>{KillTimer(hwnd,1);post(hwnd,REFRESH,0,0);return 0;}
        WM_TIMER if w==3||w==4=>{
            KillTimer(hwnd,w);let p=change(|d|d.draft);
            let b=ctrl(hwnd,if w==3{IDOK}else{TEST_ALERT});
            if !b.is_null(){SetWindowTextW(b,wide(if w==3{p.t("Enregistrer","Save")}else{p.t("Tester","Test")}).as_ptr());redraw(b);}
            return 0;
        }
        WM_TIMER if w==1=>{KillTimer(hwnd,1);post(hwnd,REFRESH,0,0);return 0;}
        WM_SYSCOLORCHANGE|WM_SETTINGCHANGE|WM_THEMECHANGED=>{
            if !window().is_null(){post(hwnd,REFRESH,1,0);}
        }
        FORM=>{if l== -1{change(|d|if d.page==6{d.render();});}else{refresh(w,l as i32);}return 0;}
        HIT=>{SetFocus(GetNextDlgTabItem(hwnd,ctrl(hwnd,NAV),0));return 0;}
        REFRESH=>{
            let r=client(hwnd);
            let focus=GetDlgCtrlID(GetFocus());
            let update=change(|d|{
                let width=((r.right*96+d.dpi as i32/2)/d.dpi as i32).max(MIN_W);
                let height=((r.bottom*96+d.dpi as i32/2)/d.dpi as i32).max(MIN_H);
                if w==0&&d.width==width&&d.height==height&&!d.controls.is_empty(){return false;}
                if w==0&&d.resize(width,height){return false;}
                d.collect();d.width=width;d.height=height;
                if w!=0||d.controls.first().is_none(){d.clear();d.paint=Paint::new(&d.draft,d.dpi);}
                d.render();true
            });
            if update&&IsWindowVisible(hwnd)!=0&&GetForegroundWindow()==hwnd{
                let c=ctrl(hwnd,focus);if !c.is_null(){SetFocus(c);}
            }
            return 0;
        }
        WM_KEYDOWN if w==VK_ESCAPE as usize=>{DestroyWindow(hwnd);return 0;}
        WM_CLOSE=>{DestroyWindow(hwnd);return 0;}
        WM_DESTROY=>{
            KillTimer(hwnd,1);set_icons(hwnd,dpi(hwnd),true);
            let d=DIALOG.with(|v|v.try_borrow_mut().ok().and_then(|mut s|s.take()));
            if let Some(mut d)=d{d.clear();}
            return 0;
        }
        _=>{}
    }
    DefWindowProcW(hwnd,msg,w,l)
}
pub fn dispatch_settings(msg:&MSG)->bool{
    let h=window();
    if h.is_null()||msg.hwnd.is_null(){return false;}
    unsafe{
        if h!=msg.hwnd&&IsChild(h,msg.hwnd)==0{return false;}
        if msg.message==WM_KEYDOWN{
            if msg.wParam==VK_OEM_COMMA as usize&&key(VK_CONTROL){return true;}
            if matches!(msg.wParam as u16,VK_ESCAPE|VK_RETURN){
                let focus=GetFocus();
                let combo=change(|d|d.controls.iter().any(|c|c.win==focus&&matches!(c.kind,Kind::Choice(_))));
                if combo&&wnd(focus,CB_GETDROPPEDSTATE,0,0)!=0{return false;}
                if msg.wParam==VK_ESCAPE as usize{if DRAG_RULE.with(|v|v.get().is_some())||REORDER.with(|v|v.get().is_some()){ReleaseCapture();return true;}if change(|d|d.editing){post(h,WM_COMMAND,RULE_BACK as usize,0);}else{post(h,WM_CLOSE,0,0);}return true;}
                let id=GetDlgCtrlID(focus);
                if id==CITY_EDIT{post(h,WM_COMMAND,CITY_ADD as usize,0);return true;}
                if id==NAV{post(h,HIT,0,0);return true;}
                if matches!(id,RULE_SAVE..=RULE_NEXT|TEST_ALERT|NOTIFICATIONS|120..=131|140..=143|CITY_ADD|160..=164|170..=174|LOCATION_LINK|UP|DOWN|CONTACT|RESTORE|IDCANCEL|IDOK|CONFIRM){post(h,WM_COMMAND,id as usize,0);return true;}
                post(h,WM_COMMAND,if change(|d|d.editing){RULE_SAVE}else{CONFIRM}as usize,0);return true;
            }
        }
        IsDialogMessageW(h,msg)!=0
    }
}
// An installer or startup shortcut may pass SW_HIDE to the first ShowWindow.
// Publish a fully rendered window only in response to an explicit request.
unsafe fn reveal(h:HWND)->bool{
    SetWindowPos(h,null_mut(),0,0,0,0,SWP_SHOWWINDOW|SWP_NOMOVE|SWP_NOSIZE|
        SWP_NOZORDER|SWP_NOACTIVATE|SWP_NOOWNERZORDER)!=0&&IsWindowVisible(h)!=0
}
pub fn show(owner:HWND,p:Prefs,drives:Vec<(usize,String)>,page:usize,simulation:Option<(u32,i32)>)->HWND{unsafe{
    let existing=window();
    if !existing.is_null(){
        if page>0{post(existing,FORM,page,NAV as isize);}
        if IsIconic(existing)!=0{ShowWindow(existing,SW_RESTORE);}
        if IsWindowVisible(existing)==0{reveal(existing);}
        SetForegroundWindow(existing);return existing;
    }
    if !register(SETTINGS,Some(procedure),CS_DBLCLKS){return null_mut();}
    let test=simulation.is_some();let (scale,w)=simulation.unwrap_or_else(||(dpi(owner),MIN_W));
    let rect=monitor(owner).rcWork;
    let mut r=RECT{left:0,top:0,right:px(w,scale),bottom:px(MIN_H,scale)};
    AdjustWindowRectExForDpi(&mut r,STYLE,0,WS_EX_CONTROLPARENT,scale);
    let(xsize,ysize)=(r.right-r.left,r.bottom-r.top);
    let x=rect.left+((rect.right-rect.left-xsize)/2).max(0);
    let y=rect.top+((rect.bottom-rect.top-ysize)/2).max(0);
    let h=CreateWindowExW(WS_EX_CONTROLPARENT,wide(SETTINGS).as_ptr(),wide("Tars").as_ptr(),STYLE,x,y,xsize,ysize,null_mut(),null_mut(),instance(),null());
    if h.is_null(){return h;}
    if test{
        let actual=client(h);SetWindowPos(h,null_mut(),0,0,xsize+(px(w,scale)-actual.right),ysize+(px(MIN_H,scale)-actual.bottom),SWP_NOMOVE|SWP_NOZORDER|SWP_NOACTIVATE);
    }
    let login=if test{true}else{install::startup()};
    let c=Paint::new(&p,scale);
    let dialog=Dialog{surfaces:RefCell::default(),hwnd:h,owner,page:page.min(ABOUT),dpi:scale,paint:c,saved:p,draft:p,login,saved_login:login,
        controls:Vec::new(),drives,selected:0,hot:None,icon:null_mut(),city_input:String::new(),located:false,locating:None,position:None,editing:false,first_rule:0,id:500,y:76,testing:test,width:w,height:MIN_H};
    DIALOG.with(|v|v.replace(Some(dialog)));
    set_icons(h,scale,false);change(|d|d.render());
    if !test{
        if !reveal(h){DestroyWindow(h);return null_mut();}
        if SetForegroundWindow(h)!=0&&GetForegroundWindow()==h{SetFocus(ctrl(h,NAV));}
        UpdateWindow(h);
    }
    h
}}
pub fn preview(page:usize,dpi:u32,en:bool,dark:bool,variant:usize)->bool{unsafe{
    let mut p=Prefs::default();p[Language]=en as i32;p[Appearance]=if dark{2}else{1};
    if page==8&&variant==6{p.set_cities("Paris;Tokyo;Lisbonne;Rio de Janeiro;Montréal");p[CityIndex]=2;}
    let h=show(null_mut(),p,vec![(2,"Windows (C:)".into()),(3,"Documents et multimédia (D:)".into())],page,Some((dpi,if variant==2{820}else{MIN_W})));
    if h.is_null(){return false;}
    if page==6&&variant>=3{
        command(h,RULE_NEW as usize);
        if variant>=4{command(h,RULE_SAVE as usize);}
        if variant==5{command(h,RULE_FIRST as usize);}
    }
    let r=client(h);
    let ok=if let Ok(canvas)=Surface::new(r.right,r.bottom,dpi,false){
        let dc=canvas.hdc();
        change(|d|d.backdrop(dc));
        let outer=crate::strip::bounds(h);let mut origin=POINT::default();
        ClientToScreen(h,&mut origin);
        SetViewportOrgEx(dc,outer.left-origin.x,outer.top-origin.y,null_mut());
        wnd(h,WM_PRINT,dc as usize,(PRF_CLIENT|PRF_CHILDREN)as isize);
        SetViewportOrgEx(dc,0,0,null_mut());
        GdiFlush();crate::checks::bitmap(&canvas)
    }else{false};
    DestroyWindow(h);ok
}}
