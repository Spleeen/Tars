// Tars - Réglages, libellés et historique en mémoire - 01/01/2027 - Nicolas Richard
use std::{collections::VecDeque,path::PathBuf,ptr::null_mut,ops::{Index,IndexMut}};
use windows_sys::Win32::{System::Registry::*,Foundation::*,System::SystemInformation::*};
use super::wide;
pub const VERSION:&str="3.10.0.0";
pub const CPU:usize=0;pub const RAM:usize=1;pub const GPU:usize=2;
pub const NET:usize=3;pub const DISK:usize=4;pub const SENSOR:usize=5;
pub const POWER:usize=6;pub const CLOCK:usize=7;pub const WEATHER:usize=8;
pub const ALL:usize=9;pub const ASTRO:usize=10;pub const COUNT:usize=11;

pub const DURATIONS:[u64;4]=[60,300,900,3600];
pub const APP_KEY:&str=r"Software\Nicolas Richard\Tars";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(usize)]
pub enum Key{
    Language,Appearance,Seconds,Visible,Mode,Adapter,Fan,Excluded,Frequency,CpuTemp,GpuFreq,GpuTemp,
    Speed,Activity,Lan,Wan,Adaptive,Thresholds,Percent,Cores,Processes,Summary,Privacy,Time24,
    AlertCpu,AlertRam,AlertGpu,AlertDisk,AlertNet,Threshold,Duration,Accent,ProcessCount,Zone,Flag,
    ClockSeconds,Totals,Offset,BarTemp,Location,Tooltips,Counts,Combined,GpuApps,NetApps,GpuRows,NetRows,Remote,Manual,Latitude,Longitude,SensorClocks,SensorFan,GpuOrder,Glass,LoadAvg,Dns,GraphStyle,DiskStyle,RainNotice,RuleSlot,RuleMetric,CityIndex,ShowUv,ShowWind,Last,
}
pub use Key::*;
// Réserver 11 positions par panneau et 3 positions par lecteur.
const TILE_KEYS:usize=COUNT*11+79;
const BASE:usize=Glass as usize;
const FIELDS:usize=Last as usize;
pub const APP_ID:&str="NicolasRichard.Tars";
pub const MAX_RULES:usize=12;
pub const ALERT_KEYS:[Key;5]=[AlertCpu,AlertRam,AlertGpu,AlertDisk,AlertNet];
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
pub struct Rule{pub metric:u8,pub level:u8,pub seconds:u16}
impl Rule{
    pub fn valid(self)->bool{(1..=5).contains(&self.metric)&&(1..=100).contains(&self.level)&&(1..=600).contains(&self.seconds)}
    pub fn name(self,p:&Prefs)->String{
        let text=match self.metric{1=>"CPU",2=>p.name(RAM),3=>"GPU",4=>p.t("Disque","Disk"),5=>p.t("Hors ligne","Offline"),_=>return p.t("Nouvelle alerte","New alert").into()};
        if self.metric==5{format!("{text}   {} s",self.seconds)}else{format!("{text}   {} %   /   {} s",self.level,self.seconds)}
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Prefs {pub fields:[i32;FIELDS],pub order:[usize;COUNT],pub tiles:[u8;TILE_KEYS],pub hidden:[u8;25],pub rules:[Rule;MAX_RULES],pub cities:[u8;256]}
impl Index<Key> for Prefs{type Output=i32;fn index(&self,k:Key)->&i32{&self.fields[k as usize]}}
impl IndexMut<Key> for Prefs{fn index_mut(&mut self,k:Key)->&mut i32{&mut self.fields[k as usize]}}
impl Default for Prefs{
    fn default()->Self{
        let mut p=Self{cities:[0;256],rules:[Rule::default();MAX_RULES],hidden:[0;25],tiles:std::array::from_fn(|i|i as u8),fields:[0;FIELDS],order:std::array::from_fn(|i|i)};
        for key in [RainNotice,ShowUv,ShowWind,Dns,CpuTemp,GpuTemp,Speed,Lan,Wan,Adaptive,Thresholds,Percent,Processes,Time24,Flag,Totals,Location,Tooltips,SensorClocks,SensorFan,GpuApps,NetApps]{p[key]=1;}
        p[RuleMetric]=1;p[Appearance]=3;p[DiskStyle]=1;p[GraphStyle]=1;p[GpuRows]=5;p[NetRows]=5;p[Combined]=31;p[Accent]=5;p[Seconds]=2;p[Visible]=31;p[Threshold]=90;p[Duration]=15;p[ProcessCount]=5;p.order[CLOCK..].rotate_left(1);p
    }
}
pub fn gpu_order(code:i32)->[usize;5]{
    let mut ids=std::array::from_fn(|i|((code>>(i*3))&7)as usize);
    let mut check=ids;check.sort_unstable();if check!=[0,1,2,3,4]{ids=[0,1,2,3,4];}ids
}
pub fn move_gpu(code:i32,from:usize,to:usize)->i32{
    let mut order=gpu_order(code);
    let (Some(a),Some(b))=(order.iter().position(|&x|x==from),order.iter().position(|&x|x==to))else{return code;};
    if a<b{order[a..=b].rotate_left(1);}else{order[b..=a].rotate_right(1);}
    order.iter().enumerate().fold(0,|v,(i,&id)|v|((id as i32)<<(3*i)))
}
pub fn registry(key:&str,name:&str)->Vec<u8>{
    unsafe{
        let mut buf=vec![0u8;4096];let mut len=buf.len() as u32;
        let err=RegGetValueW(HKEY_CURRENT_USER,wide(key).as_ptr(),wide(name).as_ptr(),RRF_RT_ANY,null_mut(),buf.as_mut_ptr().cast(),&mut len);
        if err!=ERROR_SUCCESS{return Vec::new()}
        buf.truncate(len as usize);buf
    }
}
fn number_at(b:&[u8],i:usize)->i32{
    b.get(i..i+4).and_then(|v|v.try_into().ok()).map(i32::from_le_bytes).unwrap_or(0)
}
pub fn system_dark(app:bool)->bool{
    let b=registry(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        if app{"AppsUseLightTheme"}else{"SystemUsesLightTheme"});
    b.len()==4&&number_at(&b,0)==0
}
pub fn programs()->PathBuf{PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Programs")}
pub fn install_path()->PathBuf{programs().join("Tars").join("Tars.exe")}
impl Prefs{
    pub fn on(&self,k:Key)->bool{self[k]!=0}
    pub fn apps(&self,id:usize)->bool{match id{CPU|RAM|DISK=>self.on(Processes),GPU=>self.on(GpuApps),NET=>self.on(NetApps),_=>false}}
    pub fn rows(&self,id:usize)->usize{self[match id{GPU=>GpuRows,NET=>NetRows,_=>ProcessCount}].clamp(3,8)as usize}
    pub fn has(&self,m:usize)->bool{self[Visible]&(1<<m)!=0}
    pub fn t<'a>(&self,fr:&'a str,en:&'a str)->&'a str{if self.on(Language){en}else{fr}}
    pub fn dark(&self,app:bool)->bool{match self[Appearance]{3=>system_dark(false),2=>true,1=>false,_=>system_dark(app)}}
    pub fn name(&self,id:usize)->&'static str{
        match id{
        CPU=>"CPU",RAM=>self.t("Mémoire","Memory"),GPU=>"GPU",NET=>self.t("Réseau","Network"),
        DISK=>self.t("Disques","Disks"),SENSOR=>self.t("Capteurs","Sensors"),POWER=>self.t("Alimentation","Power"),
        CLOCK=>self.t("Date et heure","Date & time"),WEATHER=>self.t("Météo","Weather"),
        ALL=>self.t("Vue combinée","Combined"),ASTRO=>self.t("Astronomie","Astronomy"),_=>""}
    }
    pub fn sanitize(&mut self){
        if ![1,2,5,10].contains(&self[Seconds]){self[Seconds]=2;}
        for(k,start,end)in[(RainNotice,0,1),(Glass,0,1),(LoadAvg,0,1),(Dns,0,1),(GraphStyle,0,2),(DiskStyle,0,2),(Language,0,1),(Appearance,0,3),(Adapter,0,2),(Fan,0,2),(Mode,0,3),(Accent,0,6),(GpuRows,3,8),(NetRows,3,8),(Latitude,-900,900),(Longitude,-1800,1800),
            (CityIndex,0,5),(ShowUv,0,1),(ShowWind,0,1),(RuleMetric,1,5),(RuleSlot,0,12),(Threshold,1,100),(Duration,1,600),(Zone,-12,14),(Offset,0,50000),(ProcessCount,3,8)]{
            self[k]=self[k].clamp(start,end);
        }
        let allowed=((1<<COUNT)-1)&!(1<<CLOCK);
        self[Visible]&=allowed;self[Combined]&=allowed&!(1<<ALL);if self[Combined]==0{self[Combined]=31;}
        if let Some(i)=self.order.iter().position(|m|*m==CLOCK){self.order[i..].rotate_left(1);}if self[Visible]==0{self[Visible]=31;}
        let mut sorted=self.order; sorted.sort_unstable();
        if sorted!=std::array::from_fn(|i|i){self.order=Self::default().order;}
    }
    fn from_bytes(src:&[u8])->Option<Self>{
        let mut p=Self::default();
        let legacy=src.starts_with(b"TRS1")&&src.len()==4*(40+COUNT+1);
        if legacy||src.len()==4*(BASE+COUNT+1)&&src.starts_with(b"TRS2"){
            let n=if legacy{40}else{BASE};
            for(i,v)in p.fields.iter_mut().take(n).enumerate(){*v=number_at(src,4+i*4);}
            for(i,m)in p.order.iter_mut().enumerate(){*m=number_at(src,4*(n+i+1)) as usize;}
            if legacy{if p[Accent]==0{p[Accent]=5;}for k in [Cores,Summary,Activity]{p[k]=0;}p[CpuTemp]=1;}
        }else if src.len()==272&&number_at(src,0)==272{
            for(i,k)in [Language,Appearance,Seconds,Visible,Mode,Adapter,Fan,Excluded].into_iter().enumerate(){p[k]=number_at(src,4+i*4);}
            for(i,k)in [Frequency,CpuTemp,GpuFreq,GpuTemp,Speed,Activity,Lan,Wan,Adaptive,Thresholds,Percent,Cores,Processes].into_iter().enumerate(){p[k]=src[36+i] as i32;}
            for(i,k)in [Summary,Privacy,Time24,AlertCpu,AlertRam,AlertDisk,AlertGpu,AlertNet].into_iter().enumerate(){p[k]=src[50+i] as i32;}
            for(i,k)in [(60,Threshold),(64,Duration),(112,Accent),(116,ProcessCount),(264,Zone)]{p[k]=number_at(src,i);}
            for(i,m)in p.order.iter_mut().enumerate(){*m=number_at(src,68+4*i) as usize;}
            p[Flag]=src[268].into();p[ClockSeconds]=src[269].into();p[Totals]=src[270].into();
        }else{return None}
        if p.on(Privacy){p[Lan]=0;p[Wan]=0;p[Dns]=0;}
        p[Privacy]=0; // L’affichage dépend désormais de chaque champ.
        p.sanitize();Some(p)
    }
    pub fn load()->Self{
        for name in ["Options","Preferences"]{
            if let Some(mut p)=Self::from_bytes(&registry(APP_KEY,name)){
                p.read_panel(&registry(APP_KEY,"PanelOptions"));
                p.read_details(&registry(APP_KEY,"Details35"));
                return p;
            }
        }
        Self::default()
    }
    fn bytes(&self)->Vec<u8>{
        let mut out=b"TRS2".to_vec();
        for v in &self.fields[..BASE]{out.extend(v.to_le_bytes());}
        for v in self.order{out.extend((v as i32).to_le_bytes());}out
    }
    fn panel_bytes(&self)->Vec<u8>{
        let mut b=b"TP01".to_vec();
        for v in &self.fields[BASE..=RainNotice as usize]{b.extend(v.to_le_bytes());}
        b.extend(self.tiles);b
    }
    fn read_panel(&mut self,b:&[u8]){
        if !b.starts_with(b"TP01"){return;}
        let Some(offset)=b.len().checked_sub(TILE_KEYS)else{return;};
        let count=match offset{24=>5,28=>6,_=>return};
        for(i,v)in self.fields[BASE..BASE+count].iter_mut().enumerate(){*v=number_at(b,4+4*i);}
        let mut sorted=self.tiles;
        sorted.copy_from_slice(&b[offset..]);sorted.sort_unstable();
        if sorted==std::array::from_fn(|i|i as u8){
            self.tiles.copy_from_slice(&b[offset..]);
        }
        self.sanitize();
    }
    pub fn cities_text(&self)->&str{std::str::from_utf8(&self.cities).unwrap_or("").trim_end_matches('\0')}
    pub fn places(&self)->impl Iterator<Item=&str>{self.cities_text().split(';').map(str::trim).filter(|s|!s.is_empty()).take(5)}
    pub fn city(&self)->Option<&str>{self.places().nth((self[CityIndex]as usize).checked_sub(1)?)}
    pub fn change_city(&mut self,from:usize,to:Option<usize>)->bool{
        let mut places:Vec<_>=self.places().map(str::to_owned).collect();
        if from>=places.len()||to.is_some_and(|i|i>=places.len()){return false;}
        let active=self.city().map(str::to_owned);
        let item=places.remove(from);
        if let Some(i)=to{places.insert(i,item);}
        self.set_cities(&places.join(";"));
        self[CityIndex]=places.iter().position(|v|Some(v)==active.as_ref()).map_or(0,|i|i as i32+1);
        true
    }
    pub fn add_city(&mut self,name:&str)->bool{
        let name=name.trim();
        if name.is_empty()||name.contains(';')||self.places().count()>=5||self.places().any(|s|s.to_lowercase()==name.to_lowercase()){return false;}
        let mut cities=self.cities_text().trim_matches(';').to_owned();
        if !cities.is_empty(){cities.push(';');}cities.push_str(name);
        if cities.len()>=255{return false;}
        self.set_cities(&cities);true
    }
    pub fn set_cities(&mut self,txt:&str){
        self.cities.fill(0);let mut n=txt.len().min(255);while !txt.is_char_boundary(n){n-=1;}
        self.cities[..n].copy_from_slice(&txt.as_bytes()[..n]);
        if self[CityIndex]as usize>self.places().count(){self[CityIndex]=0;}
    }
    pub fn sync_alert_flags(&mut self){
        for(i,key)in ALERT_KEYS.iter().enumerate(){self[*key]=self.rules.iter().any(|r|r.metric==i as u8+1)as i32;}
    }
    fn details(&self)->Vec<u8>{
        let mut b=b"TD01".to_vec();
        b.extend([self[CityIndex]as u8,self[ShowUv]as u8,self[ShowWind]as u8]);
        b.extend(self.hidden);b.extend(self.cities);
        for rule in self.rules{b.extend([rule.metric,rule.level]);b.extend(rule.seconds.to_le_bytes());}
        b
    }
    fn read_details(&mut self,b:&[u8]){
        if b.len()==288+MAX_RULES*4&&b.starts_with(b"TD01"){
            self[CityIndex]=b[4]as i32;self[ShowUv]=b[5]as i32;self[ShowWind]=b[6]as i32;
            self.hidden.copy_from_slice(&b[7..32]);self.cities.copy_from_slice(&b[32..288]);
            for(slot,row)in self.rules.iter_mut().zip(b[288..].chunks_exact(4)){
                let r=Rule{metric:row[0],level:row[1],seconds:u16::from_le_bytes([row[2],row[3]])};
                if r.valid(){*slot=r;}
            }
        }else{
            for(i,k)in ALERT_KEYS.iter().enumerate(){if self.on(*k){
                self.rules[i]=Rule{metric:i as u8+1,level:self[Threshold]as u8,seconds:self[Duration]as u16};
            }}
        }
        self.sanitize();self.sync_alert_flags();
    }
    pub fn removed(&self,menu:usize,id:usize)->bool{
        let i=Self::tile_index(menu,id);self.hidden[i/8]&(1<<(i%8))!=0
    }
    pub fn remove(&mut self,menu:usize,id:usize){
        let i=Self::tile_index(menu,id);self.hidden[i/8]|=1<<(i%8);
    }
    pub fn restore_tiles(&mut self,menu:usize)->bool{
        let before=self.hidden;
        for id in 0..if menu==DISK{79}else{11}{
            let i=Self::tile_index(menu,id);self.hidden[i/8]&=!(1<<(i%8));
        }
        before!=self.hidden
    }
    fn tile_index(menu:usize,id:usize)->usize{
        if menu==DISK{11*COUNT+id}else{menu*11+id}
    }
    pub fn rank(&self,menu:usize,id:usize)->usize{
        if menu==GPU{return gpu_order(self[GpuOrder]).iter().position(|&i|i==id).unwrap_or(5);}
        self.tiles[Self::tile_index(menu,id)]as usize
    }
    pub fn move_tile(&mut self,menu:usize,src:usize,dst:usize){
        if menu==GPU{self[GpuOrder]=move_gpu(self[GpuOrder],src,dst);return;}
        let (a,b)=(self.rank(menu,src),self.rank(menu,dst));
        for v in &mut self.tiles{
            let i=*v as usize;
            if i==a{*v=b as u8;}
            else if a<i&&i<=b{*v-=1;}
            else if b<=i&&i<a{*v+=1;}
        }
    }
    pub fn save(&self)->bool{
        let details=self.details();
        if unsafe{RegSetKeyValueW(HKEY_CURRENT_USER,wide(APP_KEY).as_ptr(),wide("Details35").as_ptr(),REG_BINARY,details.as_ptr().cast(),details.len()as u32)}!=0{return false;}
        let extra=self.panel_bytes();
        if unsafe{RegSetKeyValueW(HKEY_CURRENT_USER,wide(APP_KEY).as_ptr(),wide("PanelOptions").as_ptr(),REG_BINARY,extra.as_ptr().cast(),extra.len() as u32)}!=0{return false;}
        let b=self.bytes();
        unsafe{RegSetKeyValueW(HKEY_CURRENT_USER,wide(APP_KEY).as_ptr(),wide("Options").as_ptr(),REG_BINARY,b.as_ptr().cast(),b.len() as u32)==0}
    }
    pub fn num(&self,x:f64,n:usize)->String{
        if !x.is_finite()||x<0.{return "—".into()}
        let v=format!("{x:.n$}");if self.on(Language){v}else{v.replace('.',",")}
    }
    pub fn pct(&self,x:f64)->String{
        if x<0.{return "—".into()}
        format!("{}{}",self.num(x,0),self.t(" %","%"))
    }
    pub fn small_pct(&self,x:f64)->String{if x<0.{"—".into()}else{format!("{x:.0}%")}}
    pub fn size(&self,mut x:f64,small:bool)->String{
        if x<0.{return "—".into()}
        let u=if self.on(Language){["B","KB","MB","GB","TB","PB"]}else{["o","Ko","Mo","Go","To","Po"]};
        let mut i=0;while x>=1023.95&&i<5{x/=1024.;i+=1;}
        format!("{} {}",self.num(x,usize::from(i>0&&(!small||x<9.95))),u[i])
    }
    pub fn speed(&self,x:f64,small:bool)->String{
        if x<0.{"—".into()}else{self.size(x,small)+"/s"}
    }
    pub fn degree(&self,x:f64)->String{if x<0.{"—".into()}else{format!("{x:.0} °C")}}
    pub fn freq(&self,x:f64)->String{if x<=0.{"—".into()}else{self.num(x/1000.,2)+" GHz"}}
    pub fn clock(&self,local:bool,offset:i32)->String{
        unsafe{let mut t=SYSTEMTIME::default();if local{GetLocalTime(&mut t)}else{GetSystemTime(&mut t)};
        let h=(i32::from(t.wHour)+offset).rem_euclid(24);
        let suffix=if self.on(Time24){""}else if h<12{" AM"}else{" PM"};
        let hh=if self.on(Time24){h}else{(h+11)%12+1};
        let sec=if self.on(ClockSeconds){format!(":{:02}",t.wSecond)}else{String::new()};
        format!("{hh:02}:{:02}{sec}{suffix}",t.wMinute)}
    }
}
pub fn ratio(used:f64,total:f64)->f64{if used<0.||total<=0.{-1.}else{(used*100./total).clamp(0.,100.)}}
pub fn duration(p:&Prefs,t:u64)->String{
    let (d,h,m)=(t/86400,t/3600%24,t/60%60);
    let mut parts=Vec::with_capacity(3);
    if d>0{parts.push(format!("{} {}",d,if d==1{p.t("jour","day")}else{p.t("jours","days")}));}
    if h>0{parts.push(format!("{h} h"));}
    if m>0||parts.is_empty(){parts.push(format!("{m} min"));}
    parts.join(" ")
}
#[derive(Clone,Default)]
pub struct ProcessInfo{
    pub name:String,pub count:u32,pub cpu:f64,pub gpu:f64,pub net:f64,pub ram:u64,pub read:f64,pub write:f64,
}
#[derive(Clone)]
pub struct Frame{
    pub raw:sensors::Frame,pub ms:u64,pub uptime:u64,pub mhz:f64,pub ct:f64,pub tj:f64,pub watts:f64,
    pub source:&'static str,pub temperature:Vec<f64>,pub core:Vec<f64>,pub avg:[f64;3],
    pub gpu_pids:std::collections::HashMap<u32,f64>,pub tcp_bytes:bool,pub dns:String,pub ping:Option<u32>,pub adapter:String,pub ip:String,pub index:u32,pub mbps:f64,pub labels:[String;26],
    pub activity:[f64;26],pub read:[f64;26],pub write:[f64;26],
    pub battery:f64,pub ac:bool,pub saver:bool,pub remaining:i32,
    pub private_ram:f64,pub cache:f64,pub ranking_ready:bool,pub total_procs:u32,pub threads:u32,
    pub processes:Vec<ProcessInfo>,pub gpu_target:f64,
}
impl Default for Frame{
    fn default()->Self{
        Self{raw:sensors::Frame{cpu:-1.,gpu:-1.,kernel:-1.,temp:-1.,rx:-1.,tx:-1.,used:-1.,vram:-1.,power:-1.,fan:-1.,clock:-1.,rpm:-1.,..Default::default()},
          ms:0,uptime:0,mhz:-1.,ct:-1.,tj:-1.,watts:-1.,source:"",temperature:vec![],core:vec![],avg:[-1.;3],
          gpu_pids:Default::default(),tcp_bytes:false,dns:String::new(),ping:None,adapter:String::new(),ip:String::new(),index:0,mbps:-1.,labels:Default::default(),activity:[-1.;26],read:[-1.;26],write:[-1.;26],
          battery:-1.,ac:true,saver:false,remaining:-1,private_ram:-1.,cache:-1.,ranking_ready:false,total_procs:0,threads:0,processes:vec![],gpu_target:-1.}
    }
}
impl std::ops::Deref for Frame{type Target=sensors::Frame;fn deref(&self)->&Self::Target{&self.raw}}
impl Frame{
    pub fn mem(&self)->f64{ratio(self.ram,self.total)}
    pub fn video(&self)->f64{ratio(self.used,self.vram)}
    pub fn drives(&self,p:&Prefs)->impl Iterator<Item=usize>+'_{
        let mask=p[Excluded];(0..26).filter(move |&i| self.disks[i]>0.&&mask&(1<<i)==0)
    }
    pub fn drive(&self,i:usize)->String{
        let name=&self.labels[i];let letter=(65+i as u8) as char;
        if name.is_empty(){format!("{letter}:")}else{format!("{name} ({letter}:)")}
    }
    pub fn filled(&self,i:usize)->f64{ratio(self.disks[i]-self.free[i],self.disks[i])}
    pub fn disk_pct(&self,p:&Prefs)->String{
        let v=self.metric(DISK,p);
        if !p.on(Activity)&&(99.5..100.).contains(&v){">99%".into()}else{p.small_pct(v)}
    }
    pub fn metric(&self,id:usize,p:&Prefs)->f64{match id{
        CPU|ALL=>self.cpu,GPU=>self.gpu,RAM=>self.mem(),SENSOR=>self.temp,POWER=>self.battery,
        DISK=>self.drives(p).map(|d|if p.on(Activity){self.activity[d]}else{self.filled(d)}).fold(-1.,f64::max),_=>-1.}}
    pub fn title(&self,m:usize,p:&Prefs)->&'static str{if m==DISK&&self.drives(p).count()==1{p.t("Disque","Disk")}else{p.name(m)}}
}
pub type History=VecDeque<Point>;
pub struct Point{pub watts:[f32;2],pub cores:Vec<u8>,pub ms:u64,pub stats:[(f32,f32);COUNT],pub disks:Vec<(usize,f32,f32,f32)>}
pub fn record(h:&mut History,f:&Frame,p:&Prefs){
    if h.back().is_some_and(|x|f.ms<=x.ms){return;}
    if h.back().is_some_and(|x|f.ms-x.ms>30000){h.clear();}
    let mut stats=[(-1.,-1.);COUNT];
    let mut put=|id:usize,x:f64,y:f64|stats[id]=(x as f32,y as f32);
    put(CPU,f.cpu,f.kernel);put(GPU,f.gpu,-1.);put(RAM,f.mem(),-1.);put(NET,f.tx,f.rx);
    put(SENSOR,if p.on(GpuTemp){f.temp}else{-1.},if p.on(CpuTemp){f.ct}else{-1.});put(POWER,f.battery,-1.);put(DISK,f.metric(DISK,p),-1.);
    let disks=f.drives(p).map(|d|(d,f.activity[d] as f32,f.read[d] as f32,f.write[d] as f32)).collect();
    h.push_back(Point{watts:[f.watts as f32,f.power as f32],cores:f.core.iter().map(|&v|if v<0.{255}else{v.round().min(100.)as u8}).collect(),ms:f.ms,stats,disks});
    while h.len()>3601||h.front().is_some_and(|x|f.ms-x.ms>3600000){h.pop_front();}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn panel_roundtrip(){
        let mut p=Prefs::default();
        assert!(!p.on(Glass)&&p.on(Dns)&&!p.on(LoadAvg)&&!p.on(Privacy));
        p.move_tile(CPU,0,4);p.move_tile(NET,2,0);p.move_tile(DISK,77,0);
        p[GraphStyle]=2;p[Glass]=0;
        let mut q=Prefs::from_bytes(&p.bytes()).unwrap();
        assert_eq!(q[GraphStyle],1);q.read_panel(&p.panel_bytes());assert_eq!(p,q);
        assert!(q.rank(CPU,0)>q.rank(CPU,4)&&q.rank(NET,2)<q.rank(NET,0)&&q.rank(DISK,77)<q.rank(DISK,0));
    }
    #[test]fn distinguish_capacity(){
        let mut f=Frame::default();let mut p=Prefs::default();
        f.raw.disks[2]=1000.;f.raw.free[2]=4.;f.activity[2]=4.;
        assert_eq!(f.disk_pct(&p),">99%");f.raw.free[2]=0.;assert_eq!(f.disk_pct(&p),"100%");
        p[Activity]=1;assert_eq!(f.disk_pct(&p),"4%");p[Excluded]=4;assert_eq!(f.disk_pct(&p),"—");
    }
    #[test]fn favorites_keep_selection(){
        let mut p=Prefs::default();assert!(p.add_city("  Lyon "));assert!(p.add_city("Tokyo"));
        p[CityIndex]=2;assert!(!p.add_city("lyon"));assert!(!p.add_city("Lille;Caen"));
        assert!(p.change_city(0,Some(1)));assert_eq!(p.city(),Some("Tokyo"));
        assert!(p.change_city(0,None));assert_eq!(p[CityIndex],0);
    }
    #[test]fn move_tiles(){let code=move_gpu(0,0,2);assert_eq!(gpu_order(code),[1,2,0,3,4]);assert_eq!(gpu_order(move_gpu(code,0,1)),gpu_order(0));}
    #[test]fn upgrade(){let mut p=Prefs::default();p[Cores]=1;p[Offset]=125;p[Visible]|=1<<CLOCK;p.order.swap(0,3);
        let mut b=p.bytes();b[..4].copy_from_slice(b"TRS1");b.drain(164..4*(BASE+1));
        let q=Prefs::from_bytes(&b).unwrap();assert_eq!(q[Offset],125);assert_eq!(q.order[0],NET);
        assert!(q.on(CpuTemp)&&q.on(Tooltips)&&!q.has(CLOCK)&&!q.on(Cores)&&!q.on(Counts)&&!q.on(Summary)&&!q.on(Activity));}
    #[test]fn prefs_roundtrip(){let mut p=Prefs::default();p[Language]=1;p[Offset]=126;p.order.swap(0,3);assert_eq!(Prefs::from_bytes(&p.bytes()),Some(p));assert!(Prefs::from_bytes(&[0;2]).is_none());}
    #[test]fn drive_plural(){let mut f=Frame::default();let p=Prefs::default();f.raw.disks[2]=1.;assert_eq!(f.title(DISK,&p),"Disque");f.raw.disks[4]=1.;assert_eq!(f.title(DISK,&p),"Disques");}
    #[test]fn uptime_and_migration(){
        let mut p=Prefs::default();
        assert_eq!(duration(&p,196140),"2 jours 6 h 29 min");
        assert_eq!(duration(&p,86400),"1 jour");
        assert_eq!(duration(&p,43),"0 min");
        p[GraphStyle]=2;p.move_tile(CPU,0,2);
        let mut b=p.panel_bytes();b.drain(24..28);
        let mut q=Prefs::default();q.read_panel(&b);
        assert!(q.on(RainNotice));assert_eq!(p,q);
        p[RainNotice]=0;q.read_panel(&p.panel_bytes());assert!(!q.on(RainNotice));
    }
    #[test]fn duplicate_readings_keep_the_curve(){
        let mut f=Frame::default();let mut h=History::new();
        for ms in [1000,2000,2000,1900,3000]{f.ms=ms;record(&mut h,&f,&Prefs::default());}
        assert_eq!(h.len(),3);
    }
    #[test]fn extras_roundtrip(){
        let mut p=Prefs::default();p[AlertGpu]=1;p.read_details(&[]);assert_eq!(p.rules[2].metric,3);
        p.remove(DISK,78);p.remove(RAM,4);p.set_cities("Paris; Montréal");p[CityIndex]=2;
        let mut q=Prefs::default();q.read_details(&p.details());assert_eq!(q.city(),Some("Montréal"));
        assert!(q.removed(DISK,78));assert!(q.restore_tiles(DISK));assert!(q.removed(RAM,4));assert!(!q.removed(DISK,78));
    }
    #[test]fn history_gap(){let mut f=Frame::default();let mut h=History::new();record(&mut h,&f,&Prefs::default());f.ms=31000;record(&mut h,&f,&Prefs::default());assert_eq!(h.len(),1);}
}
