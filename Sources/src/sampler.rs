// Tars - Collecte asynchrone, file bornée et alertes - 01/01/2027 - Nicolas Richard
use crate::{model::*,online::*,telemetry::*,strip::{locate,Slot}};
use windows_sys::Win32::{Foundation::HWND,UI::{WindowsAndMessaging::*,Input::KeyboardAndMouse::*},System::Com::*};
use std::{sync::{Arc,Mutex,Condvar},thread,ptr::null_mut};
pub const SAMPLES:u32=WM_APP+1;
pub const GEOMETRY:u32=WM_APP+2;
pub const DATA:u32=WM_APP+3;
#[derive(Clone,Copy)]
struct Job{prefs:Prefs,open:usize,reset:bool,fast:bool}
#[derive(Default)]
struct Queue{job:Option<Job>,quit:bool,cool:bool}
#[derive(Default)]
struct Port{queue:Mutex<Queue>,ready:Condvar}
#[derive(Default)]
pub struct Ranking{pub at:u64,rows:[Vec<ProcessInfo>;5]}
impl Ranking{
    pub fn items(&self,id:usize,now:u64)->&[ProcessInfo]{
        if now.saturating_sub(self.at)>11500{return &[];}
        &self.rows[match id{RAM=>1,DISK=>2,GPU=>3,NET=>4,_=>0}]
    }
}
pub struct Reading{pub frame:Frame,pub rows:Option<Ranking>,pub cold:bool,pub job_id:usize,pub settings:Prefs}
type Mail<T>=Arc<Mutex<Option<T>>>;
pub struct Worker{
    geometry:std::sync::mpsc::SyncSender<()>,port:Arc<Port>,pub readings:Mail<Reading>,pub slot:Mail<Slot>,pub internet:Mail<(u64,Online)>,thread:Option<thread::JoinHandle<()>>,
}
fn signal<T>(h:usize,msg:u32,dest:&Mail<T>,item:T){
    *dest.lock().unwrap_or_else(|e|e.into_inner())=Some(item);
    unsafe{PostMessageW(h as HWND,msg,0,0);}
}
pub fn take<T>(mail:&Mail<T>)->Option<T>{mail.lock().unwrap_or_else(|e|e.into_inner()).take()}
impl Worker{
    pub fn new(hwnd:HWND)->Option<Self>{
        let (geometry,requests)=std::sync::mpsc::sync_channel(1);
        let mut worker=Self{geometry,port:Default::default(),readings:Default::default(),slot:Default::default(),internet:Default::default(),thread:None};
        let h=hwnd as usize;let input=worker.port.clone();let result=worker.readings.clone();let slot=worker.slot.clone();
        // MSAA et UI Automation peuvent attendre Explorer. Ne jamais bloquer les relevés.
        thread::Builder::new().name("Tars layout".into()).spawn(move||{
            unsafe{CoInitializeEx(null_mut(),COINIT_MULTITHREADED as u32);}
            while requests.recv().is_ok(){signal(h,GEOMETRY,&slot,locate());}
            unsafe{CoUninitialize();}
        }).ok()?;
        let thread=thread::Builder::new().name("Tars".into()).spawn(move||{
            // The one-slot queue bounds work. Lowering this thread's priority can starve
            // the first sample and leave plots blank for a minute under sustained load.
            unsafe{CoInitializeEx(null_mut(),COINIT_MULTITHREADED as u32);}
            let mut sensor=Collector::default();
            let mut needs_seed=true;
            loop{
                let (job,cool)={
                    let q=input.queue.lock().unwrap_or_else(|e|e.into_inner());
                    let mut q=input.ready.wait_while(q,|q|!q.quit&&q.job.is_none()&&!q.cool).unwrap_or_else(|e|e.into_inner());
                    if q.quit{break;}
                    (q.job.take(),std::mem::take(&mut q.cool))
                };
                if cool{sensor.cool();}
                let Some(job)=job else{continue};
                let id=job.open;let p=job.prefs;
                if needs_seed||job.reset{
                    sensor.reset();needs_seed=false;
                    let first=Frame{ms:tick(),raw:sensors::sample(0,None),..Default::default()};
                    signal(h,SAMPLES,&result,Reading{frame:first,rows:None,cold:false,job_id:COUNT,settings:p});
                }
                let frame=sensor.read(&p,id,false,job.fast);
                let rows=p.apps(id).then(||Ranking{at:frame.ms,rows:sensor.cached(8)});
                let cold=rows.is_some()&&id!=RAM&&sensor.cold();
                signal(h,SAMPLES,&result,Reading{frame,rows,cold,job_id:id,settings:p});
            }
            drop(sensor);
            unsafe{CoUninitialize();}
        }).ok()?;
        worker.thread=Some(thread);Some(worker)
    }
    pub fn measure(&self,prefs:Prefs,open:usize,reset:bool,fast:bool){
        let mut q=self.port.queue.lock().unwrap_or_else(|e|e.into_inner());
        let reset=reset||q.job.is_some_and(|job|job.reset);
        q.job=Some(Job{prefs,open,reset,fast});
        self.port.ready.notify_one();
    }
    pub fn cool(&self){
        let mut q=self.port.queue.lock().unwrap_or_else(|e|e.into_inner());
        if q.job.is_some_and(|j|j.open==POWER){q.job=None;}
        q.cool=true;self.port.ready.notify_one();
    }
    pub fn arrange(&self){
        let _=self.geometry.try_send(());
    }
    pub fn network(&self,window:HWND,online:&mut Online,generation:u64,p:Prefs,net:bool,wx:bool,stamp:u64,adapter:u32){
        if online.busy||!net&&!wx{return;}
        online.busy=true;
        let h=window as usize;let mail=self.internet.clone();let cache=online.clone();
        let permission=if wx{consent(&cache,&p,stamp)}else{None};
        if thread::Builder::new().name("Tars Internet".into()).spawn(move||{
            let initialized=unsafe{CoInitializeEx(null_mut(),COINIT_MULTITHREADED as u32)}>=0;
            let reply=refresh(cache,net,wx,stamp,adapter,p,permission);
            if initialized{unsafe{CoUninitialize();}}
            signal(h,DATA,&mail,(generation,reply));
        }).is_err(){online.busy=false;online.failed_weather=wx;online.failed_ip=net;}
    }
}
impl Drop for Worker{
    fn drop(&mut self){
        {let mut q=self.port.queue.lock().unwrap_or_else(|e|e.into_inner());q.quit=true;}
        self.port.ready.notify_one();
        if let Some(t)=self.thread.take(){if t.is_finished(){let _=t.join();}}
    }
}
pub fn cadence(p:&Prefs,open:usize,saver:bool,idle:bool,hidden:bool)->u32{
    let base=p[Seconds].clamp(1,10)as u32*1000;
    if open!=COUNT{return base;}
    if hidden&&p.on(Adaptive){return 10000;}
    
    if p.on(Adaptive)&&(idle||saver){base.max(if saver{10000}else{5000})}else{base}
}
pub fn idle()->bool{unsafe{
    let mut last=LASTINPUTINFO{cbSize:std::mem::size_of::<LASTINPUTINFO>()as u32,dwTime:0};
    GetLastInputInfo(&mut last)!=0&&(tick()as u32).wrapping_sub(last.dwTime)>=60000
}}
#[derive(Default)]
pub struct Alarms{since:[u64;MAX_RULES],fired:[bool;MAX_RULES]}
fn alert_message(p:&Prefs,f:&Frame,rule:Rule,v:f64)->String{
    let t=|a,b|p.t(a,b);
    let elapsed=if rule.seconds%60==0{format!("{} min",rule.seconds/60)}else{format!("{} s",rule.seconds)};
    if rule.metric==5{return format!("{}  —  {elapsed}",t("Connexion perdue","Connection lost"));}
    let metric=match rule.metric{1=>"CPU",2=>p.name(RAM),3=>"GPU",_=>t("Disque","Disk")};
    let temp=match rule.metric{1=>f.ct,3=>f.temp,_=>-1.};
    let hot=match rule.metric{1=>f.tj>0.&&temp>=f.tj-10.,3=>f.target>0.&&temp>=f.target||f.limit>0.&&temp>=f.limit-5.,_=>false};
    let flame=if hot{"🔥 "}else{""};
    let heat=if temp>0.{format!("   {}",p.degree(temp))}else{String::new()};
    let mut body=format!("{flame}{metric}  {}{heat}   —   {} {} / {elapsed}",p.pct(v),t("seuil","limit"),p.pct(rule.level as f64));
    if rule.metric==4{
        if let Some(i)=f.drives(p).max_by(|&a,&b|f.filled(a).total_cmp(&f.filled(b))){
            body.push_str(&format!("\n{}   {} {}",if p.on(Privacy){format!("{}:",(65+i as u8)as char)}else{f.drive(i)},p.size(f.free[i],false),t("libres","free")));
        }
    }else if !p.on(Privacy){
        let score=|r:&ProcessInfo|match rule.metric{1=>r.cpu,2=>r.ram as f64,_=>r.gpu};
        if let Some(top)=f.processes.iter().filter(|r|score(r)>0.&&score(r).is_finite()).max_by(|a,b|score(a).total_cmp(&score(b))){
            let amount=if rule.metric==2{p.size(score(top),false)}else{p.pct(score(top).min(100.))};
            let name:String=top.name.chars().filter(|c|!c.is_control()).take(44).collect();
            body.push_str(&format!("\n{}   {name}   {amount}",t("En tête","Top app")));
        }
    }
    body
}
impl Alarms{
    pub fn read(&mut self,p:&Prefs,f:&Frame)->Option<String>{
        let disk=if p.on(AlertDisk){f.drives(p).map(|d|f.filled(d)).fold(-1.,f64::max)}else{-1.};
        let mut msg=Vec::new();
        for(i,rule)in p.rules.iter().enumerate(){
            let v=match rule.metric{1=>f.cpu,2=>f.mem(),3=>f.gpu,4=>disk,5 if f.index==0=>100.,_=>-1.};
            if !rule.valid()||!v.is_finite()||v<rule.level as f64{self.since[i]=0;self.fired[i]=false;continue;}
            if self.since[i]==0{self.since[i]=f.ms;}
            if !self.fired[i]&&f.ms.saturating_sub(self.since[i])>=rule.seconds as u64*1000{
                self.fired[i]=true;
                msg.push(alert_message(p,f,*rule,v));
            }
        }
        (!msg.is_empty()).then(||msg.join("\n"))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn open_cadence(){let mut p=Prefs::default();for n in [1,2,5,10]{p[Seconds]=n;for id in 0..COUNT{assert_eq!(cadence(&p,id,false,false,false),n as u32*1000);}}}
    #[test]fn idle_budget(){
        let mut p=Prefs::default();p[Seconds]=1;
        assert_eq!(cadence(&p,COUNT,false,true,false),5000);assert_eq!(cadence(&p,COUNT,false,false,true),10000);
        assert_eq!(cadence(&p,CPU,false,false,false),1000);
        p[Adaptive]=0;assert_eq!(cadence(&p,COUNT,true,true,true),1000);
    }
    #[test]fn independent_alerts(){
        let mut a=Alarms::default();let mut p=Prefs::default();
        p.rules[0]=Rule{metric:1,level:70,seconds:1};p.rules[1]=Rule{metric:1,level:90,seconds:3};
        let mut f=Frame::default();f.raw.cpu=88.;f.ms=1;a.read(&p,&f);
        f.ms=1001;assert!(a.read(&p,&f).unwrap().contains("70 %"));
        f.raw.cpu=99.;f.ms+=1000;assert!(a.read(&p,&f).is_none());
        f.ms+=3000;assert!(a.read(&p,&f).unwrap().contains("90 %"));
        assert!(a.read(&p,&f).is_none());
    }
    #[test]fn contextual_alerts(){
        let mut p=Prefs::default();p[Privacy]=0;
        let mut f=Frame::default();f.tj=100.;
        f.processes=vec![ProcessInfo{name:"Browser".into(),cpu:54.,ram:256000,..Default::default()},ProcessInfo{name:"Editor".into(),cpu:20.,ram:320000,..Default::default()}];
        let mut rule=Rule{metric:1,level:80,seconds:60};
        assert!(alert_message(&p,&f,rule,95.).contains("Browser"));
        assert!(!alert_message(&p,&f,rule,95.).contains('🔥'));
        f.ct=94.;assert!(alert_message(&p,&f,rule,95.).contains('🔥'));
        rule.metric=2;assert!(alert_message(&p,&f,rule,95.).contains("Editor"));
        p[Privacy]=1;assert!(!alert_message(&p,&f,rule,95.).contains("Editor"));
    }
    #[test]fn sustained(){
        let mut a=Alarms::default();let mut p=Prefs::default();p[AlertCpu]=1;p.rules[0]=Rule{metric:1,level:90,seconds:15};
        let mut f=Frame::default();f.raw.cpu=97.;f.ms=400;
        assert_eq!(a.read(&p,&f),None);f.ms+=14999;assert_eq!(a.read(&p,&f),None);
        f.ms+=1;assert!(a.read(&p,&f).is_some());f.ms+=30000;assert_eq!(a.read(&p,&f),None);
        f.raw.cpu=3.;a.read(&p,&f);f.raw.cpu=100.;f.ms+=1;assert_eq!(a.read(&p,&f),None);
    }
}
