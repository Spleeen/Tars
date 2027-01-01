// Tars - Panneaux de mesures, navigation et choix des périodes - 01/01/2027 - Nicolas Richard
use crate::{model::*,draw::*,graphs::*,online::*};
use windows_sys::Win32::{System::{SystemInformation::GetLocalTime,Threading::GetActiveProcessorCount},Foundation::SYSTEMTIME};
pub const FOOT:i32=52;
pub fn width(id:usize)->i32{if matches!(id,DISK|NET|WEATHER|CLOCK|ASTRO){340}else{316}}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
pub enum Action{
    #[default]None, LocationSettings,EditTiles,Remove(usize),Restore,NextCity,Settings,About,Tile(usize),Quit,Manager,Network,Power,Clock,Storage,Toggle,Local,Public,
    Configure(usize),Go(usize),Drive(usize),Span(usize),Month(i32),ResetMonth,Pin,ResetPosition,
}
impl Action{
    pub fn tip(self,p:&Prefs)->String{
        match self{
            Self::LocationSettings=>p.t("Ouvrir la localisation Windows","Open Windows location settings"),Self::EditTiles=>p.t("Modifier les tuiles","Edit tiles"),Self::Restore=>p.t("Rétablir les tuiles","Restore tiles"),
            Self::Remove(_)=>p.t("Retirer la tuile","Remove tile"),Self::NextCity=>p.t("Ville suivante","Next location"),
            Self::None=>"",Self::Settings|Self::Configure(_)=>p.t("Réglages   Ctrl+,","Settings   Ctrl+,"),
            Self::Toggle=>p.t("Afficher ou masquer dans la barre","Show or hide on taskbar"),
            Self::About=>p.t("À propos","About"),Self::Tile(_)=>p.t("Déplacer cette tuile","Move this tile"),
            Self::Manager=>p.t("Gestionnaire des tâches","Task Manager"),
            Self::Quit=>p.t("Quitter","Quit"),Self::Network=>p.t("Paramètres réseau","Network settings"),
            Self::Power=>p.t("Paramètres d’alimentation","Power settings"),
            Self::Clock=>p.t("Paramètres de date et d’heure","Date & time settings"),
            Self::Storage=>p.t("Paramètres de stockage","Storage settings"),
            Self::Local|Self::Public=>p.t("Copier l’adresse","Copy address"),Self::Go(id)=>p.name(id),
            Self::Drive(i)=>return format!("{} {}:",p.t("Ouvrir","Open"),(65+i as u8)as char),
            Self::Span(i)=>return range(p,i).to_string(),
            Self::Month(-1)=>p.t("Mois précédent","Previous month"),
            Self::Month(_)=>p.t("Mois suivant","Next month"),
            Self::ResetMonth=>p.t("Aujourd’hui","Today"),Self::Pin=>p.t("Épingler le panneau","Pin panel"),
            Self::ResetPosition=>p.t("Ancrer le groupe à droite","Dock indicators to the right"),
        }.into()
    }
}
#[derive(Clone,Copy)]
pub struct Hit{pub x:f32,pub y:f32,pub w:f32,pub h:f32,pub action:Action}
impl Hit{
    pub fn contains(&self,x:f32,y:f32)->bool{x>=self.x&&x<self.x+self.w&&y>=self.y&&y<self.y+self.h}
}
pub fn range(p:&Prefs,i:usize)->&'static str{match i{0=>"1 min",1=>"5 min",2=>"15 min",_=>p.t("1 h","1 hr")}}
#[derive(Clone,Copy,Debug)]
pub struct Lift{
    pub src:usize,pub start:(f32,f32),pub offset:f32,
    pub top:f32,pub active:bool,pub dest:Option<usize>
}
impl Lift{
    pub fn update(&mut self,point:(f32,f32),threshold:(f32,f32),targets:&[((f32,f32),usize)],w:f32,bottom:f32){
        let(x,y)=point;
        if !self.active&&(x-self.start.0).abs()<threshold.0&&(y-self.start.1).abs()<threshold.1{return;}
        self.active=true;
        self.top=y-self.offset;
        self.dest=if x>=8.&&x<w-8.&&y>=0.&&y<bottom{
            targets.iter().find(|((a,b),_)|y>=a-4.&&y<b+4.).map(|t|t.1)
        }else{None};
    }
}
#[derive(Default,Clone)]
pub struct Interaction{
    pub editing:bool,pub lift:Option<Lift>,pub targets:Vec<((f32,f32),usize)>,pub tile:Option<usize>,pub hot:Action,pub down:Action,pub focus:Action,pub scroll:i32,pub month:i32,pub span:usize,
    pub pointer:Option<(f32,f32)>,pub pinned:bool,pub copied:Action,
}
#[derive(Clone,Copy,PartialEq)]
enum Block {
    Chart(usize),Cores,Summary,Load,Applications,Memory,Thermal,Extras,VRam,Data(Option<usize>),
    Adapter,Address,Totals,Disk(usize),Busy(usize),Info(&'static str),Sensor,Energy,Watts,
    Time,Calendar,Forecast,Hours,Days,Sky,Light,Ultraviolet,Shortcut(usize)
}
pub struct Plan{pub height:i32,blocks:Vec<(Block,i32,i32)>}
fn available_cores(f:&Frame)->usize{
    if f.core.is_empty(){unsafe{GetActiveProcessorCount(0).clamp(1,64)as usize}}else{f.core.len()}
}
impl Block{
    fn tile(self,menu:usize)->Option<usize>{
        use Block::*;
        Some(match self{
            Chart(GPU)|Chart(CPU)|Memory|Data(None)|Sensor|Energy|Time|Forecast|Sky=>0,
            Chart(POWER)=>2,
            Chart(_)|Cores|VRam|Adapter|Watts|Calendar|Hours=>1,
            Thermal|Summary|Address|Days=>2,
            Extras|Load|Totals|Light=>3,
            Applications if menu==DISK=>78,
            Applications|Ultraviolet=>4,
            Disk(i)=>3*i,Busy(i)=>3*i+1,Data(Some(i))=>3*i+2,
            Shortcut(m)=>m,Info(_)=>return None,
        })
    }
}
impl Plan{
    pub fn targets(&self,menu:usize,scroll:i32)->Vec<((f32,f32),usize)>{
        self.blocks.iter().filter_map(|&(b,y,h)|Some((((y-scroll)as f32,(y+h-scroll)as f32),b.tile(menu)?))).collect()
    }
    pub fn plots(&self,scroll:i32)->impl Iterator<Item=(i32,i32)>+'_ {
        self.blocks.iter().filter_map(move |&(b,y,h)|{
            if !matches!(b,Block::Chart(_)|Block::Busy(_)){return None;}
            let height=if b==Block::Chart(CPU){h-114}else{h-92};
            let start=y+36-scroll;Some((start,start+height))
        })
    }
    pub fn new(id:usize,p:&Prefs,f:&Frame,online:&Online)->Self{
        use Block::*;
        let mut blocks=Vec::with_capacity(12);let mut y=12;
        let mut add=|b:Block,h:i32|{let extra=if matches!(b,Chart(_)|Busy(_)|Data(_)){26}else{0};blocks.push((b,y,h+extra));y+=h+extra+8;};
        let apps=34+24*p.rows(id)as i32;
        let wait=p.t("Collecte des mesures…","Collecting data…");
        let nodata=p.t("Capteur indisponible","Sensor unavailable");
        match id{
            CPU=>{
                add(Chart(CPU),156);
                if p.on(Key::Cores){add(Cores,36+36*((available_cores(f)+3)/4)as i32);}
                if p.on(Key::Summary){add(Summary,86);}
                if p.on(Processes){add(Applications,apps);}
                add(Load,39+24*(i32::from(p.on(Counts))+i32::from(p.on(LoadAvg))));
            }
            RAM=>{
                add(Memory,118);add(Chart(RAM),128);
                if p.on(Processes){add(Applications,apps);}
            }
            GPU=>{
                let n=i32::from(p.on(GpuFreq))+i32::from(p.on(Fan));
                for k in gpu_order(p[GpuOrder]){match k{
                    0=>add(Chart(GPU),132),1=>add(VRam,76),2 if p.on(GpuTemp)=>add(Thermal,74),
                    3 if n>0=>add(Extras,16+24*n),4 if p.on(GpuApps)=>add(Applications,apps),_=>{}
                }}
                if f.gpu<0.{add(Info(if f.ms==0{wait}else{nodata}),44);}
            }
            NET=>{
                add(Data(None),152);
                if f.index==0{add(Info(if f.ms==0{wait}else{p.t("Aucun réseau connecté","No network connection")}),44);}
                else{
                    add(Adapter,64);
                    if p.on(Wan)||p.on(Lan)||p.on(Dns){
                        let rows=i32::from(p.on(Wan))+i32::from(p.on(Lan));
                        add(Address,16+28*if p.on(Dns)&&rows>0{2}else{rows.max(1)});
                    }
                    if p.on(NetApps){add(Applications,apps);}
                    if p.on(Key::Totals){add(Totals,80);}
                }
            }
            DISK=>{
                if f.drives(p).next().is_none(){add(Info(if f.ms==0{wait}else{p.t("Aucun disque sélectionné","No disks selected")}),44);}
                else{
                    for i in f.drives(p){
                        add(Disk(i),86);
                        if p.on(Activity){add(Busy(i),126);}
                        if p.on(Speed){add(Data(Some(i)),132);}
                    }
                    if p.on(Processes){add(Applications,apps);}
                }
            }
            SENSOR=>{add(Sensor,40+24*(i32::from(p.on(CpuTemp))+i32::from(p.on(GpuTemp))+2*i32::from(p.on(SensorClocks))+i32::from(p.on(SensorFan))));if p.on(CpuTemp)||p.on(GpuTemp){add(Chart(SENSOR),130);}if p.on(GpuTemp)&&f.temp>=0.{add(Thermal,74);}}
            POWER=>{add(Energy,if f.battery>=0.{136}else{90});if f.watts>=0.||f.power>=0.{add(Watts,168);}if f.battery>=0.{add(Chart(POWER),128);}}
            CLOCK=>{add(Time,if p[Zone]==0{106}else{128});add(Calendar,268);}
            WEATHER|ASTRO=>{
                if id==ASTRO{add(Sky,130);}
                if let Some(data)=&online.weather{
                    if id==WEATHER{add(Forecast,168);if !data.hours.is_empty(){add(Hours,92);}
                        if !data.days.is_empty(){add(Days,36+34*data.days.len().saturating_sub(1).min(5)as i32);}
                    }
                    if !data.solar.is_empty(){add(Light,150);}
                    if !data.uv_curve.is_empty(){add(Ultraviolet,100);}
                }else{add(Info(if !p.on(Location){p.t("Localisation désactivée","Location disabled")}else if online.blocked{p.t("Activer la localisation Windows  →","Enable Windows location  →")}else if online.no_position{p.t("Position indisponible. Choisir une ville  →","Location unavailable. Choose a city  →")}else if online.failed_weather{p.t("Prévisions indisponibles","Forecast unavailable")}else{p.t("Recherche des prévisions…","Fetching forecast…")}),50);}
            }
            ALL=>{
                for m in p.order{if m!=ALL&&p[Combined]&(1<<m)!=0{add(Shortcut(m),44);}}
            }
            _=>{}
        }
        blocks.retain(|(b,_,_)|b.tile(id).is_none_or(|k|!p.removed(id,k)));
        if id!=ALL||(0..COUNT).any(|i|p.rank(ALL,i)!=ALL*11+i){
            blocks.sort_by_key(|(b,_,_)|b.tile(id).map(|k|p.rank(id,k)).unwrap_or(usize::MAX));
        }
        y=12;
            for (_,top,height) in &mut blocks{*top=y;y+=*height+8;}
        Self{height:y+FOOT-4,blocks}
    }
}
pub struct Panel<'a>{
    pub s:&'a Surface,pub c:&'a Theme,pub p:&'a Prefs,pub f:&'a Frame,pub online:&'a Online,
    pub hist:&'a History,pub id:usize,pub state:&'a Interaction,pub rows:&'a[ProcessInfo],
    pub hits:Vec<Hit>,pub w:f32,pub height:f32,pub y:f32,
}
impl<'a> Panel<'a>{
    pub fn paint(&mut self,plan:&Plan){
        let s=self.s;let c=self.c;let p=self.p;let f=self.f;
        let bottom=self.height-FOOT as f32;
        s.clip(0.,0.,self.w,bottom);
        let lift=self.state.lift.filter(|d|d.active);
        // Le même contenu est rendu au premier plan, sans nouveau contrôle ni fenêtre.
        for floating in [false,true]{
        if floating&&lift.is_none(){break;}
        for &(b,y,h)in &plan.blocks{
            self.y=(y-self.state.scroll)as f32;let h=h as f32;
            let id=b.tile(self.id);
            let held=lift.is_some_and(|d|id==Some(d.src));
            if floating!=held{
                if held{s.opacity(8.,self.y,self.w-16.,h,c.green,8.,0.09);}
                continue;
            }
            if floating{self.y=lift.unwrap().top.clamp(4.,(bottom-h-4.).max(4.));}
            let hit_count=self.hits.len();
            if self.y+h<0.||self.y>=bottom{continue;}
            let action=match b{
                Block::Summary=>Action::Go(GPU),Block::Thermal if self.id!=SENSOR=>Action::Go(SENSOR),
                Block::Adapter=>Action::Network,Block::Disk(i)=>Action::Drive(i),
                Block::Energy=>Action::Power,Block::Time=>Action::Clock,Block::Memory=>Action::Manager,
                Block::Applications=>Action::Manager,Block::Info(_) if self.id==DISK||self.id==NET=>Action::Configure(if self.id==DISK{5}else{4}),
                Block::Info(_) if matches!(self.id,WEATHER|ASTRO)&&self.online.blocked=>Action::LocationSettings,Block::Info(_) if matches!(self.id,WEATHER|ASTRO)=>Action::Configure(8),Block::Shortcut(id)=>Action::Go(id),Block::Sky=>Action::Go(WEATHER),
                Block::Light if self.id==WEATHER=>Action::Go(ASTRO),
                _=>Action::None,
            };
            let y=self.y;
            s.fill(8.,y,self.w-16.,h,c.card,8.);
            if c.high{s.stroke(8.,y,self.w-16.,h,c.ink,8.,1.);}
            if let Some(k)=id{
                self.hits.push(Hit{x:8.,y,w:self.w-16.,h,action:Action::Tile(k)});
                if self.state.focus==Action::Tile(k)||self.state.tile==Some(k){
                    s.stroke(9.,y+1.,self.w-18.,h-2.,c.green,7.,2.);
                }
            }
            self.region(8.,y,self.w-16.,h,action,8.);
            match b{
                Block::Chart(mid)=>self.chart(Plot::Module(mid),mid,h-26.),
                Block::Busy(i)=>self.chart(Plot::Drive(i),DISK,h-26.),
                Block::Cores=>self.cores(),Block::Summary=>self.summary(),Block::Load=>self.load(),
                Block::Applications=>self.apps(),Block::Memory=>self.memory(),Block::Thermal=>self.thermal(),
                Block::VRam=>self.vram(),Block::Extras=>self.extras(),
                Block::Data(i)=>self.rates(i,h-26.),Block::Adapter=>{
                    self.pair(8.,&f.adapter,&if f.mbps>0.{format!("{} Mbit/s",p.num(f.mbps,0))}else{"—".into()},c.ink);
                    self.pair(32.,p.t("Ping passerelle","Gateway ping"),&f.ping.map(|v|if v==0{"< 1 ms".into()}else{format!("{v} ms")}).unwrap_or("—".into()),c.ink);
                }
                Block::Address=>self.address(),Block::Totals=>self.totals(),Block::Disk(i)=>self.disk(i),
                Block::Info(msg)=>s.label(msg,16.,y,self.w-32.,h,if action==Action::LocationSettings{c.blue}else{c.muted},13.,Center,false),
                Block::Sensor=>self.sensors(),Block::Energy=>self.energy(),Block::Watts=>self.watts(),Block::Time=>self.time(),Block::Calendar=>self.calendar(),
                Block::Shortcut(m)=>self.shortcut(m),
                _=>self.sky(b)
            }
            if self.state.editing&&!floating&&self.state.targets.len()>1{
                if let Some(k)=id{
                    let (x,cy)=(13.,y+10.);
                    s.dot(x,cy,9.5,c.selected);
                    for dy in [-3.25,3.25]{s.segment((x-3.25,cy-dy),(x+3.25,cy+dy),c.positive,1.65);}
                    self.region(x-12.,cy-12.,24.,24.,Action::Remove(k),11.);
                }
            }
            if floating{
                self.hits.truncate(hit_count);
                s.stroke(8.,y,self.w-16.,h,c.green,8.,1.5);
            }
        }
        if !floating{if let Some(d)=lift{
            if let Some(((top,end),_))=self.state.targets.iter().find(|t|Some(t.1)==d.dest&&t.1!=d.src){
                let source=self.state.targets.iter().find(|t|t.1==d.src).map(|t|t.0.0).unwrap_or(*top);
                let line=if source<*top{*end+4.}else{*top-4.};
                s.fill(10.,line-1.5,self.w-20.,3.,c.green,1.5);
            }
        }}
        }
        s.unclip();
        if plan.height as f32>self.height{
            let full=plan.height as f32-FOOT as f32;
            let size=((bottom-12.)*bottom/full).max(28.);
            let offset=(bottom-12.-size)*self.state.scroll as f32/(full-bottom).max(1.);
            s.fill(self.w-5.,6.+offset,3.,size,c.gray,1.5);
        }
        self.footer();
    }
    fn region(&mut self,x:f32,y:f32,w:f32,h:f32,action:Action,r:f32){
        if action==Action::None{return;}
        self.hits.push(Hit{x,y,w,h,action});
        let (c,s,st)=(self.c,self.s,self.state);
        if st.hot==action||st.down==action{
            s.opacity(x,y,w,h,c.ink,r,if st.down==action{0.14}else{0.075});
        }
        if st.focus==action{s.stroke(x+1.,y+1.,w-2.,h-2.,c.blue,r-1.,2.);}
    }
    fn footer(&mut self){
        let (s,c,p)=(self.s,self.c,self.p);
        let y=self.height-FOOT as f32;
        s.fill(0.,y,self.w,FOOT as f32,c.bg,0.);
        s.label(self.f.title(self.id,p),16.,y+5.,self.w-228.,32.,c.muted,13.,Left,true);
        let mut actions=[(Action::Settings,"\u{e713}"),(Action::Pin,"\u{e718}"),
            (Action::Toggle,if p.has(self.id){"\u{e738}"}else{"\u{e710}"}),
            (Action::EditTiles,if self.state.editing{"\u{e73e}"}else{"\u{e70f}"}),(Action::None,""),(Action::None,"")];
        if (0..if self.id==DISK{79}else{11}).any(|k|p.removed(self.id,k)){actions[4]=(Action::Restore,"\u{e7a7}");}
        if matches!(self.id,WEATHER|ASTRO)&&p.on(Location)&&p.places().next().is_some(){
            actions[if actions[4].0==Action::None{4}else{5}]=(Action::NextCity,"\u{e76c}");
        }
        for (i,(cmd,icon)) in actions.into_iter().enumerate(){
            if cmd==Action::None{continue;}
            let x=self.w-40.-34.*i as f32;
            self.region(x,y+5.,32.,32.,cmd,5.);
            let selected=cmd==Action::Pin&&self.state.pinned||cmd==Action::EditTiles&&self.state.editing;
            s.icon(icon,x,y+5.,32.,32.,if selected{c.blue}else{c.ink},15.);
            if selected{s.fill(x+10.,y+33.,12.,2.,c.blue,1.);}
        }
    }
    fn head(&self,label:&str,detail:&str){
        let w=self.w-40.;
        self.s.label(label,20.,self.y+7.,if detail.is_empty(){w}else{w*0.52},21.,self.c.ink,13.,Left,true);
        self.s.label(detail,20.+w*0.52,self.y+7.,w*0.48,21.,self.c.muted,12.,Right,false);
    }
    fn pair(&self,y:f32,name:&str,value:&str,ink:u32){
        let w=self.w-40.;let left=w*0.54;
        self.s.label(name,20.,self.y+y,left,23.,self.c.muted,13.,Left,false);
        self.s.label(value,22.+left,self.y+y,w-left-2.,23.,ink,13.,Right,true);
    }
    fn spans(&mut self,top:f32){
        let s=self.s;let c=self.c;let p=self.p;
        let x=(self.w-192.)/2.;
        for i in 0..4{
            let left=x+48.*i as f32;let active=self.state.span==i;
            if active{s.fill(left,top,46.,23.,c.track,5.);}
            self.region(left,top,46.,23.,Action::Span(i),5.);
            s.label(range(p,i),left,top,46.,23.,if active{c.ink}else{c.muted},12.,Center,active);
        }
    }
    fn chart(&mut self,which:Plot,id:usize,h:f32){
        let(s,c,p,f,w,y)=(self.s,self.c,self.p,self.f,self.w-40.,self.y);
        self.spans(y+h);let secs=DURATIONS[self.state.span];
        let value=if let Plot::Drive(i)=which{f.activity[i]}else{f.metric(id,p)};
        let drive;
        let title=if let Plot::Drive(i)=which{
            drive=format!("{}:  {}",(65+i as u8)as char,p.t("Activité","Activity"));
            drive.as_str()
        }else if id==SENSOR{p.t("Températures","Temperatures")}else{p.name(id)};
        s.label(title,20.,y+6.,w*0.55,24.,c.ink,14.,Left,true);
        let number=if id==SENSOR{p.degree(if p.on(GpuTemp){value}else{f.ct})}else{p.pct(value)};
        let tint=if id==SENSOR{c.heat(f)}else if value>33.{c.status(value)}else{c.ink};
        s.label(&number,20.+w*0.55,y+4.,w*0.45,28.,tint,18.,Right,true);
        let tall=h-if id==CPU{88.}else if id==SENSOR{66.}else{46.};
        let gx=60.;let gy=y+36.;
        let gw=w-40.;
        plot(s,c,self.hist,which,secs,gx,gy,gw,tall,false,0);
        s.label(if id==SENSOR{"120°"}else{"100%"},16.,gy-6.,36.,16.,c.muted,11.,Right,true);
        s.label(if id==SENSOR{"0°"}else{"0%"},16.,gy+tall-10.,36.,16.,c.muted,11.,Right,false);
        let baseline=gy+tall+8.;
        if id==CPU{
            let user=if f.cpu>=0.&&f.kernel>=0.{f.cpu-f.kernel}else{-1.};
            for (j,(name,val)) in [(p.t("Utilisateur","User"),user),(p.t("Système","System"),f.kernel)].into_iter().enumerate(){
                let x=20.+j as f32*(w*0.5+12.);
                s.label(name,x,baseline,w*0.5-59.,20.,c.muted,12.5,Left,false);
                s.label(&p.small_pct(val),x+w*0.5-59.,baseline,47.,20.,c.ink,12.5,Right,true);
            }
            for (j,(name,val)) in [(p.t("Fréquence","Clock"),if p.on(Frequency)&&f.mhz>0.{p.freq(f.mhz)}else{String::new()}),
                (p.t("Température","Temperature"),if p.on(CpuTemp)&&f.ct>=0.{p.degree(f.ct)}else{String::new()})].into_iter().enumerate(){
                if val.is_empty(){continue;}
                let x=20.+j as f32*(w*0.5+12.);
                s.label(name,x,baseline+20.,w*0.5-64.,20.,c.muted,11.5,Left,false);
                s.label(&val,x+w*0.5-71.,baseline+20.,59.,20.,c.ink,11.5,Right,true);
            }
        }else if id==SENSOR{
            let mut labels=Vec::new();
            if p.on(GpuTemp)&&f.temp>0.{labels.push(format!("GPU   {}",p.degree(f.temp)));}
            if p.on(CpuTemp)&&f.ct>0.{labels.push(format!("CPU   {}",p.degree(f.ct)));}
            s.label(&labels.join("         "),20.,baseline,w,18.,c.ink,12.,Left,true);
        }
        if !p.on(Tooltips){return;}
        if let Some((x2,y2))=self.state.pointer.filter(|&(x2,y2)|x2>=gx&&x2<=gx+gw&&y2>=gy&&y2<=gy+tall){
            let _=y2;let age=((1.-(x2-gx)/gw)*secs as f32)as u64;
            let at=plot_end(self.hist,secs).saturating_sub(age*1000);
            let Some(latest)=self.hist.back().map(|pt|pt.ms)else{return};
            if at>latest{return;}
            let age=(latest-at)/1000;
            let i=self.hist.partition_point(|r|r.ms<at);
            if let Some(item)=self.hist.get(i).filter(|r|r.ms.abs_diff(at)<(p[Seconds].max(5)as u64+1)*1000){
                let a=which.channels(item).0 as f64;
                let caption=if id==SENSOR{p.degree(if p.on(GpuTemp){a}else{which.channels(item).1 as f64})}else{p.pct(a)};
                s.fill(x2,gy,1.,tall,c.muted,0.);
                let x3=(x2-51.).clamp(gx,gx+gw-102.);
                s.fill(x3,gy+4.,102.,24.,if c.high{c.selected}else{0x006548},5.);
                s.label(&format!("−{} s    {caption}",age),x3+2.,gy+4.,98.,24.,c.positive,12.,Center,true);
            }
        }
    }
    fn cores(&self){
        let(s,c,p,f,w,y)=(self.s,self.c,self.p,self.f,self.w-40.,self.y);
        self.head(p.t("Charge par cœur","Per-core load"),"");
        let n=available_cores(f);let cols=n.min(4);let width=w/cols as f32;
        for i in 0..n{
            let v=f.core.get(i).copied().unwrap_or(-1.);
            let x=20.+(i%cols)as f32*width;let base=y+60.+(i/cols)as f32*36.;
            s.label(&format!("{}   {}",i+1,p.small_pct(v)),x,base-31.,width-6.,15.,c.ink,11.,Center,true);
            let pts:Vec<_>=self.hist.iter().rev().take(40).enumerate().filter_map(|(j,r)|{
                let u=*r.cores.get(i)?;if u>100{return None;}
                Some((x+width-6.-(width-8.)*j as f32/39.,base-u as f32*0.14))
            }).collect();
            s.trace(&pts,base,c.status(v),0.11,1.35,None);
        }
    }
    fn summary(&self){
        let(s,c,p,f,y)=(self.s,self.c,self.p,self.f,self.y);
        ring(s,c,51.,y+43.,27.,f.gpu,c.status(f.gpu),&p.small_pct(f.gpu),"GPU");
        let w=self.w-115.;
        s.label("VRAM",94.,y+10.,w*0.5,20.,c.ink,12.,Left,true);
        s.label(&p.pct(f.video()),94.+w*0.5,y+10.,w*0.5,20.,c.ink,12.,Right,true);
        meter(s,c,94.,y+33.,w,6.,f.video(),c.status(f.video()));
        s.label(&p.size(f.used,false),94.,y+47.,w*0.54,24.,c.muted,13.,Left,false);
        if p.on(GpuTemp){s.label(&p.degree(f.temp),94.+w*0.54,y+46.,w*0.46,24.,c.heat(f),15.,Right,true);}
    }
    fn apps(&self){
        let(s,c,p,w,y)=(self.s,self.c,self.p,self.w-40.,self.y);
        let disk=self.id==DISK;
        self.head(p.t("Applications","Applications"),match self.id{DISK=>"",RAM=>"RAM",GPU=>"GPU",NET=>if self.f.tcp_bytes{"TCP / s"}else{p.t("Connexions TCP","TCP connections")},_=>"CPU"});
        if disk{for (k,label) in [p.t("Lecture","Read"),p.t("Écriture","Write")].iter().enumerate(){
            s.label(label,20.+w-153.+k as f32*78.,y+7.,75.,21.,c.muted,12.,Right,true);
        }}
        if self.rows.is_empty(){
            let status=if !self.f.ranking_ready{p.t("Mesure en cours…","Measuring…")}else{p.t("Aucune activité mesurée","No activity measured")};
            s.label(status,20.,y+26.,w,p.rows(self.id)as f32*24.,c.muted,13.,Center,false);
        }
        let base=self.rows.first().map(|v|match self.id{GPU=>v.gpu,NET=>v.net,RAM=>v.ram as f64,DISK=>v.read+v.write,_=>v.cpu}).unwrap_or(1.).max(1.);
        for(i,r)in self.rows.iter().take(p.rows(self.id)).enumerate(){
            let top=y+27.+24.*i as f32;
            let name=if r.count>1{format!("{}  × {}",r.name,r.count)}else{r.name.clone()};
            let score=match self.id{GPU=>r.gpu,NET=>r.net,RAM=>r.ram as f64,DISK=>r.read+r.write,_=>r.cpu};
            s.dot(24.,top+12.,3.,mix(c.muted,c.blue,(100.*score/base).clamp(0.,100.)as u32));
            let column=if disk{156.}else{90.};
            s.label(&name,35.,top,w-column-15.,24.,c.ink,13.,Left,false);
            if disk{
                for(k,v)in [r.read,r.write].into_iter().enumerate(){
                    s.label(&p.speed(v,true),20.+w-153.+k as f32*78.,top,75.,24.,c.ink,12.,Right,true);
                }
            }else{
                let value=if self.id==NET{if self.f.tcp_bytes{p.speed(score,true)}else{p.num(score,0)}}else if self.id==RAM{p.size(r.ram as f64,false)}else{format!("{}{}",p.num(score.min(100.),1),p.t(" %","%"))};
                s.label(&value,20.+w-90.,top,90.,24.,c.ink,13.,Right,true);
            }
        }
    }
    fn load(&self){
        let(c,f,p)=(self.c,self.f,self.p);
        let avg=f.avg.map(|v|p.small_pct(v)).join("   ");
        let shift=if p.on(LoadAvg){0.}else{24.};
        if p.on(LoadAvg){self.pair(7.,p.t("Moy. 1 - 5 - 15 min","Avg. 1 - 5 - 15 min"),&avg,c.ink);}
        self.pair(30.-shift,p.t("Durée d’activité","Uptime"),&duration(p,f.uptime),c.ink);
        if p.on(Counts){self.pair(53.-shift,p.t("Processus - threads","Processes - threads"),&if f.total_procs==0{"—".into()}else{format!("{}  -  {}",f.total_procs,f.threads)},c.ink);}
    }
    fn memory(&self){
        let(s,c,p,f,w,y)=(self.s,self.c,self.p,self.f,self.w-40.,self.y);
        ring(s,c,66.,y+59.,39.,f.mem(),c.status(f.mem()),&p.small_pct(f.mem()),"RAM");
        let x=124.;let len=w+20.-x;
        let available=(f.total-f.ram).max(0.);
        let private=f.private_ram>=0.&&f.private_ram<=f.ram;
        let partitions=[
            (p.t("Processus","Processes"),f.private_ram,c.blue),
            (if private{p.t("Autre usage","Other in use")}else{p.t("Utilisée","In use")},f.ram-f.private_ram.max(0.),if private&&c.colors{c.amber}else{c.blue}),
            (p.t("Disponible","Available"),available,c.gray)
        ];
        let mut start=x;
        for (i,(caption,n,color))in partitions.into_iter().skip(usize::from(!private)).enumerate(){
            let t=y+if private{9.}else{17.}+i as f32*26.;
            s.dot(x+4.,t+11.,3.5,color);
            s.label(caption,x+15.,t,len*0.56-15.,22.,c.muted,12.5,Left,false);
            s.label(&p.size(n,false),x+len*0.56,t,len*0.44,22.,c.ink,12.5,Right,true);
            if f.total>0.{
                let segment=len*(n/f.total).clamp(0.,1.)as f32;
                if segment>1.{s.fill(start,y+92.,segment-1.,7.,color,2.);}
                start+=segment;
            }
        }
    }
    fn vram(&self){
        let(s,c,p,f,w,y)=(self.s,self.c,self.p,self.f,self.w-40.,self.y);
        self.head("VRAM",&p.pct(f.video()));
        meter(s,c,20.,y+34.,w,7.,f.video(),c.status(f.video()));
        s.label(&format!("{}   /   {}",p.size(f.used,false),p.size(f.vram,false)),20.,y+44.,w,23.,c.muted,13.,Right,false);
    }
    fn thermal(&self){
        let(s,c,p,f,w,y)=(self.s,self.c,self.p,self.f,self.w-40.,self.y);
        let heat=c.heat(f);
        s.thermometer(21.,y+14.,heat);
        s.label(p.t("Température GPU","GPU temperature"),44.,y+10.,w-114.,24.,c.ink,13.,Left,true);
        s.label(&p.degree(f.temp),w-70.,y+7.,90.,30.,heat,20.,Right,true);
        let detail=if f.limit>0.{format!("{}   {}",p.t("Seuil de ralentissement","Slowdown threshold"),p.degree(f.limit))}
                   else if f.temp<0.{p.t("Mesure indisponible","Reading unavailable").into()}
                   else{p.t("Température du capteur","Sensor reading").into()};
        s.label(&detail,20.,y+39.,w,22.,c.muted,12.5,Left,false);
    }
    fn extras(&self){
        let(c,p,f)=(self.c,self.p,self.f);let mut y=8.;
        if p.on(GpuFreq){self.pair(y,p.t("Fréquence","Clock speed"),&p.freq(f.clock),c.ink);y+=24.;}
        if p.on(Fan){
            let label=if p[Fan]==1{p.pct(f.fan)}else if f.rpm<0.{"—".into()}else{format!("{} {}",p.num(f.rpm,0),p.t("tr/min","RPM"))};
            self.pair(y,p.t("Ventilateur","Fan speed"),&label,c.ink);
        }
    }
    fn rates(&mut self,i:Option<usize>,h:f32){
        let(s,c,p,f,w,y)=(self.s,self.c,self.p,self.f,self.w-40.,self.y);
        let (a,b,which)=if let Some(i)=i{(f.read[i],f.write[i],Plot::Io(i))}else{(f.tx,f.rx,Plot::Module(NET))};
        let violet=c.secondary();
        for(j,(v,name)) in [(a,if i.is_some(){p.t("Lecture","Read")}else{"↑"}),(b,if i.is_some(){p.t("Écriture","Write")}else{"↓"})].into_iter().enumerate(){
            let x=20.+(j as f32)*w/2.;
            let color=if j==0{c.blue}else{violet};
            if i.is_some(){
                let align=if j==0{Left}else{Right};
                s.label(name,x,y+6.,w*0.5,18.,color,12.,align,true);
                s.label(&p.speed(v,false),x,y+24.,w*0.5,26.,c.ink,16.,if j==0{Left}else{Right},true);
            }else{
                let right=j==1;
                s.label(name,if right{20.+w-22.}else{x},y+8.,22.,34.,color,20.,Center,true);
                s.label(&p.speed(v,false),if right{x+3.}else{x+23.},y+8.,w*0.5-26.,34.,c.ink,16.,if right{Right}else{Left},true);
            }
        }
        if h>60.{self.spans(y+h);plot(s,c,self.hist,which,DURATIONS[self.state.span],20.,y+50.,w,h-63.,false,p[if i.is_some(){DiskStyle}else{GraphStyle}]);}
    }
    fn address(&mut self){
        let(p,s,c)=(self.p,self.s,self.c);let mut y=self.y+8.;
        let both=p.on(Wan)||p.on(Lan);
        let col=if p.on(Dns){self.w-148.}else{self.w-40.};
        if p.on(Dns){
            let val=if self.f.dns.is_empty(){"—"}else{&self.f.dns};
            let x=if both{self.w-118.}else{20.};
            s.label("DNS",x,y,98.,28.,c.muted,12.,if both{Right}else{Left},false);
            s.label(val,if both{x-8.}else{108.},y+if both{28.}else{0.},
                if both{106.}else{self.w-128.},28.,c.ink,12.,Right,true);
        }
        for (key,a,addr,name) in [(Wan,Action::Public,self.online.address.as_str(),p.t("IP publique","Public IP")),(Lan,Action::Local,self.f.ip.as_str(),p.t("IP locale","Local IP"))]{
            if !p.on(key){continue;}
            let hidden=p.on(Privacy);
            if !hidden&&!addr.is_empty(){self.region(12.,y,col+16.,28.,a,4.);}
            let value=if hidden{p.t("Masquée","Hidden")}else if !addr.is_empty(){addr}else if key==Wan&&!self.online.failed_ip{p.t("Recherche…","Looking up…")}else{"—"};
            s.label(if self.state.copied==a{p.t("Copiée","Copied")}else{name},20.,y,78.,28.,c.muted,12.,Left,false);
            s.label(value,94.,y,col-74.,28.,c.ink,if p.on(Dns){12.}else{13.},Right,true);
            y+=28.;
        }
    }
    fn totals(&self){
        let(f,p,c)=(self.f,self.p,self.c);
        let s=self.s;
        for (i,(name,v)) in [(p.t("Total envoyé","Total sent"),f.tx_total),(p.t("Total reçu","Total received"),f.rx_total)].into_iter().enumerate(){
            let x=20.+(self.w-40.)*0.5*i as f32;
            let col=(self.w-40.)*0.5;
            s.label(name,x,self.y+8.,col,24.,c.muted,12.5,Center,false);
            s.label(&p.size(v,false),x,self.y+32.,col,32.,c.ink,17.,Center,true);
        }
    }
    fn disk(&self,i:usize){
        let(s,c,p,f,w,y)=(self.s,self.c,self.p,self.f,self.w-40.,self.y);
        let v=f.filled(i);let name=if f.labels[i].is_empty(){format!("{} ({})",p.t("Disque local","Local disk"),f.drive(i))}else{f.drive(i)};
        s.label(&name,20.,y+8.,w-74.,24.,c.ink,14.,Left,true);
        s.label(&if (99.5..100.).contains(&v){">99%".into()}else{p.pct(v)},20.+w-74.,y+8.,74.,24.,c.status(v),15.,Right,true);
        meter(s,c,20.,y+38.,w,7.,v,c.status(v));
        s.label(&format!("{}   {}",p.t("Libre","Free"),p.size(f.free[i],false)),20.,y+52.,w*0.5,23.,c.muted,12.5,Left,false);
        s.label(&format!("Total   {}",p.size(f.disks[i],false)),20.+w*0.5,y+52.,w*0.5,23.,c.muted,12.5,Right,false);
    }
    fn sensors(&self){
        let(p,c,f)=(self.p,self.c,self.f);
        self.head(p.name(SENSOR),"");
        let unavailable=p.t("Indisponible","Unavailable");
        let mut y=28.;
        if p.on(CpuTemp){self.pair(y,"CPU",&if f.ct>0.{p.degree(f.ct)}else{unavailable.into()},c.ink);y+=24.;}
        if p.on(GpuTemp){self.pair(y,"GPU",&p.degree(f.temp),c.heat(f));y+=24.;}
        if p.on(SensorClocks){self.pair(y,p.t("Fréquence CPU","CPU clock"),&p.freq(f.mhz),c.ink);self.pair(y+24.,p.t("Fréquence GPU","GPU clock"),&p.freq(f.clock),c.ink);y+=48.;}
        if p.on(SensorFan){self.pair(y,p.t("Ventilateur GPU","GPU fan"),&p.pct(f.fan),c.ink);}
    }
    fn watts(&mut self){
        let s=self.s;let c=self.c;let p=self.p;let y=self.y;let w=self.w-40.;
        let seconds=DURATIONS[self.state.span];let last=self.hist.back().map_or(0,|r|r.ms);
        let start=last.saturating_sub(seconds*1000);
        let view=||self.hist.iter().skip(self.hist.partition_point(|r|r.ms<start));
        let high=view().map(|r|r.watts[0].max(r.watts[1])).fold(1.,f32::max);
        let top=(high/10.).ceil()*10.;
        self.head(p.t("Puissance","Power draw"),&format!("{} W",p.num(top as f64,0)));
        for (i,color) in [c.blue,c.secondary()].into_iter().enumerate(){
            let mut pts=Vec::new();
            for r in view(){
                let v=r.watts[i];if v<0.{if !pts.is_empty(){s.trace(&pts,y+106.,color,0.07,1.8,None);pts.clear();}continue;}
                let x=20.+w*(1.-(last-r.ms)as f32/(seconds*1000)as f32);
                pts.push((x,y+106.-70.*v/top));
            }
            if let Some(&(x,u))=pts.last(){s.dot(x,u,2.4,color);s.trace(&pts,y+106.,color,0.07,1.8,None);}
            s.label(if i==0{"CPU"}else{"GPU"},20.+w*i as f32/2.,y+110.,w*0.5,20.,color,12.,Center,true);
        }
        self.spans(y+137.);
    }
    fn energy(&self){
        let(p,c,f)=(self.p,self.c,self.f);
        self.head(p.name(POWER),if f.ac{p.t("Secteur","AC power")}else{p.t("Batterie","Battery")});
        let watts=|x:f64|if x>=0.{format!("{} W",p.num(x,1))}else{"—".to_string()};
        self.pair(30.,"GPU",&watts(f.power),c.ink);
        self.pair(54.,"CPU",&watts(f.watts),c.ink);
        if f.battery<0.{return;}
        self.pair(78.,p.t("Économiseur","Energy saver"),if f.saver{p.t("Activé","On")}else{p.t("Désactivé","Off")},c.ink);
        self.pair(102.,p.t("Autonomie","Time remaining"),&if f.remaining>0{duration(p,f.remaining as u64)}else{"—".into()},c.ink);
    }
}
include!("calendar.rs");
