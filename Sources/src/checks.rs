// Tars - Vérifications locales sans écriture sur disque - 01/01/2027 - Nicolas Richard
use crate::{model::*,draw::*,graphs::*,strip::*,online::*,telemetry::*};
use std::io::{self,Write};
use std::time::{Instant,Duration};
use windows_sys::Win32::System::Threading::GetActiveProcessorCount;
#[link(name="kernel32")]
extern "system"{
    fn GetStdHandle(which:u32)->isize;
    fn WriteFile(file:isize,buf:*const u8,n:u32,written:*mut u32,overlapped:*mut u8)->i32;
}
include!("validation.rs");
struct Output;
impl Write for Output{
    fn write(&mut self,buf:&[u8])->io::Result<usize>{unsafe{
        let h=GetStdHandle(-11i32 as u32);
        if h==0||h== -1{return Err(io::ErrorKind::BrokenPipe.into());}
        let mut done=0;
        if WriteFile(h,buf.as_ptr(),buf.len().min(65536)as u32,&mut done,std::ptr::null_mut())==0{return Err(io::Error::last_os_error());}
        Ok(done as usize)
    }}
    fn flush(&mut self)->io::Result<()>{Ok(())}
}
pub fn report(s:&str){let _=writeln!(Output,"{s}");}
pub fn bitmap(s:&Surface)->bool{
    let mut buffer=[0u8;54];
    buffer[0..2].copy_from_slice(b"BM");
    let len=s.width*s.height*4;
    for(i,value)in [(2,54+len),(10,54),(14,40),(18,s.width),(22,-s.height),(26,1+32*65536),(34,len)]{
        buffer[i..i+4].copy_from_slice(&value.to_le_bytes());
    }
    Output.write_all(&buffer).and_then(|_|Output.write_all(s.pixels())).is_ok()
}
pub fn system_gpu()->bool{
    let mut device=crate::gpu::Adapter::default();
    let mut success=false;
    for _ in 0..5{
        let mut f=Frame::default();let timer=Instant::now();
        device.supplement(&mut f,15);
        report(&format!("WindowsGPU={}us usage={:.1} temp={} fan={:.0} rpm={} freq={} VRAM={:.0}MiB/{:.0}MiB limit={}",timer.elapsed().as_micros(),f.gpu,f.temp,f.fan,f.rpm,f.clock,f.used/1048576.,f.vram/1048576.,f.limit));
        success|=f.gpu>=0.||f.temp>0.;
        std::thread::sleep(Duration::from_millis(365));
    }
    success
}
pub fn probe()->bool{
    let p=Prefs::load();let start=Instant::now();
    let slot=locate();let l=layout(&p,slot);
    report(&format!("layout={slot:?} x={} width={} mode={} cells={} time={:.2}ms prefs(lang={},theme={},rate={},mask={})",l.x,l.width,l.mode,l.cells.len(),start.elapsed().as_secs_f64()*1000.,p[Language],p[Appearance],p[Seconds],p[Visible]));
    let mut c=Collector::default();let mut times=Vec::new();
    let mut opts=Prefs::default();opts[Frequency]=1;opts[GpuFreq]=1;
    let mut h=History::new();
    for menu in [COUNT,COUNT,CPU,RAM,CPU,GPU,GPU,NET,NET,DISK,COUNT,POWER,POWER,POWER]{
        let timer=Instant::now();let mut f=c.read(&opts,menu,false,true);
        if opts.apps(menu){f.processes=c.cached(opts.rows(menu))[match menu{CPU=>0,RAM=>1,GPU=>3,NET=>4,_=>2}].clone();}
        if menu==NET{report(&format!("dns={} gateway={} tcp_rates={}",!f.dns.is_empty(),f.ping.is_some(),f.tcp_bytes));}
        times.push(timer.elapsed().as_micros());
        if menu==POWER{report(&format!("power cpu={} gpu={} rpm={}",f.watts,f.power,f.rpm));}
        let chrome=f.processes.iter().find(|r|r.name.eq_ignore_ascii_case("chrome")).map(|r|r.count).unwrap_or(0);
        report(&format!("menu={menu} t={}us cpu={:.1} cpuTemp={} freq={:.0} cores={} gpu={} gpuTemp={} target={} limit={} VRAM={} disks={} busy={:.1} net={} rows={} chrome_instances={} total_procs={}",times.last().unwrap(),f.cpu,f.ct,f.mhz,f.core.len(),f.gpu,f.temp,f.target,f.limit,f.vram>0.,f.drives(&opts).count(),f.activity[2],f.rx>=0.,f.processes.len(),chrome,f.total_procs));
        record(&mut h,&f,&opts);
        std::thread::sleep(Duration::from_millis(240));
    }
    c.cool();
    let retained=unsafe{!windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(crate::wide("nvml.dll").as_ptr()).is_null()};
    report(&format!("batch={} resident_nvml={retained}",c.grouped()));
    let Ok(s)=Surface::new(50,40,96,true)else{return false;};
    s.begin(0);s.label("CPU",1.,0.,48.,40.,0xffffff,12.,Center,true);if !s.finish(){return false;}
    let empty=s.pixels()[3];let opaque=s.pixels().iter().skip(3).step_by(4).max().copied().unwrap_or(0);
    report(&format!("taskbar_alpha_empty={empty} foreground={opaque} processors={} size={}",unsafe{GetActiveProcessorCount(0)},std::mem::size_of::<Frame>()));
    empty<=1&&opaque>160
}
pub fn fixture(en:bool,empty:bool)->(Prefs,Frame,History,Online){
    let mut p=Prefs::default();p[Language]=en as i32;p[Frequency]=1;p[BarTemp]=1;
    let mut f=Frame::default();let mut h=History::new();let mut a=Online::default();
    if empty{return (p,f,h,a);}
    f.raw.total=16.*1073741824.;f.raw.vram=6.*1073741824.;f.raw.used=3.68*1073741824.;
    f.raw.temp=52.;f.raw.limit=97.;f.gpu_target=83.;f.watts=19.;f.raw.power=32.;f.raw.fan=31.;
    f.mhz=3775.;f.raw.clock=1520.;f.ct=57.;f.source="CPU";f.tj=100.;
    f.raw.disks[2]=512.*1073741824.;f.raw.free[2]=68.*1073741824.;f.labels[2]="Windows".into();
    f.dns="192.0.2.1".into();f.ping=Some(2);f.index=3;f.adapter="Ethernet".into();f.mbps=1000.;f.ip="192.0.2.18".into();a.address="203.0.113.8".into();
    f.core=vec![22.,67.,42.,16.];f.avg=[27.,54.,36.];f.threads=1572;f.total_procs=118;f.uptime=9237;
    f.raw.tx_total=1420.*1048576.;f.raw.rx_total=14.*1073741824.;f.private_ram=5.8*1073741824.;f.cache=3267.*1048576.;
    for(i,(name,count,mem,v)) in [("Chrome",14,2936,12.7),("Photos",1,844,6.1),("Explorer",3,527,3.8),("Spotify",5,474,2.4),("Discord",6,327,1.3)].into_iter().enumerate(){
        f.processes.push(ProcessInfo{name:name.to_string(),count,ram:mem*1048576,cpu:v,gpu:v,net:(8-i)as f64,read:1750000./(1.+i as f64),write:289000./(1.+i as f64)});
    }
    for k in 0..=360{
        let t=k as f64;
        f.watts=18.+7.*(t*0.3).sin();f.raw.power=32.+9.*(t*0.15).sin();
        f.ms=k*1000;
        f.raw.cpu=if (333..=335).contains(&k){100.}else{(28.+14.*(t*0.37).sin()+7.*(t*1.41).sin()+31.*(t*0.14).cos().max(0.)).clamp(0.,100.)};
        f.raw.kernel=f.cpu*0.21;f.raw.ram=(9.0+0.28*(t*0.07).sin()+0.13*(t*0.83).sin())*1073741824.;
        f.raw.gpu=15.+11.*(t*0.72).sin()+51.*(t*0.24).sin().max(0.);
        f.raw.tx=(5.+3.*(t*0.4).sin()+2.*(t*0.13).cos())*175000.;
        f.raw.rx=(4.+2.*(t*0.43).cos()+1.47*(t*0.64).sin())*340000.;
        f.activity[2]=f.cpu*0.57;f.read[2]=f.rx*22.;f.write[2]=f.tx*8.;
        record(&mut h,&f,&p);
    }
    a.weather=Some(Weather{city:"Paris".into(),temp:16.5,feels:15.8,wind:12.,gust:25.,uv_now:2.,
        latitude:Some(48.9),solar:vec![(-1,444,1184),(0,446,1182),(1,448,1180)],
        uv_curve:(-24i32..48).map(|h|(h*60,4.*((h.rem_euclid(24)as f32-13.)*0.29).cos().max(0.))).collect(),
        offset:None,day_flags:vec![],next_snow:String::new(),code:2,daily_codes:vec![2,3,61,1,80,3,2],hourly_codes:vec![1,2,3,3,61,61],
        at:"2026-10-01T09:45".into(),rain_hours:144,next_rain:"2026-10-01T14:00".into(),
        sunrise:"07:26".into(),sunset:"19:42".into(),
        days:(1..=7).map(|d|(format!("2026-10-{d:02}"),d as f64+5.,18.+(d%3)as f64,10.*d as f64)).collect(),
        hours:(10..24).map(|t|(format!("{t:02}:00"),17.+(t%4)as f64,25.)).collect()});
    (p,f,h,a)
}
fn arg(args:&[String],index:usize,fallback:usize)->usize{args.get(index).and_then(|s|s.parse().ok()).unwrap_or(fallback)}
pub fn preview(args:&[String])->bool{
    let mode=arg(args,2,11);let dpi=arg(args,3,96).clamp(96,240)as u32;
    let en=arg(args,4,0)!=0;let dark=arg(args,5,1)!=0;let variant=arg(args,6,0);
    let(mut p,f,h,mut o)=fixture(en,variant==1);
    if variant==5{
        if let Some(v)=o.weather.as_mut(){
            v.code=86;v.gust=84.;v.uv_now=0.;v.at="2026-10-01T22:30".into();
            v.next_rain="2026-10-03T05:00".into();v.next_snow="2026-10-02T03:00".into();
            v.hourly_codes=vec![2,3,61,73,86,95];v.day_flags=vec![Some(false);6];
            for(i,hour) in v.hours.iter_mut().take(6).enumerate(){hour.0=format!("{:02}:00",(23+i)%24);}
        }
    }
    p[GraphStyle]=arg(args,7,1).min(2)as i32;p[DiskStyle]=p[GraphStyle];
    let c=Theme::new(&p,dark);
    if mode>=12{return crate::settings::preview(mode-12,dpi,en,dark,variant as usize);}
    if mode==11{
        if matches!(variant,4|5){p[Visible]|=1<<WEATHER;}
        p[Mode]=arg(args,7,0).min(3)as i32;
        let l=layout(&p,Slot{left:0,right:2400,top:0,bottom:px(40,dpi),dpi});
        let Ok(s)=Surface::new(l.width,l.slot.height(),dpi,false)else{return false};
        s.begin(c.bg);strip(&s,&c,&l,&p,&f,&h,&o,Gesture::default());
        return s.finish()&&bitmap(&s);
    }
    if mode<COUNT{
        use crate::panel::*;
        let plan=Plan::new(mode,&p,&f,&o);
        let width=width(mode);let height=plan.height.min(860);
        let Ok(s)=Surface::new(px(width,dpi),px(height,dpi),dpi,false)else{return false;};
        let mut state=Interaction{hot:if variant==2{Action::Settings}else{Action::None},..Default::default()};
        if variant==3{
            state.targets=plan.targets(mode,0);
            if let Some(&((top,_),src))=state.targets.first(){
                state.lift=Some(Lift{src,start:(80.,top+20.),offset:20.,top:top+124.,active:true,
                    dest:state.targets.get(1).map(|t|t.1)});
            }
        }
        s.begin(c.bg);
        let mut menu=Panel{s:&s,c:&c,p:&p,f:&f,online:&o,hist:&h,id:mode,state:&state,rows:&f.processes,hits:Vec::new(),w:width as f32,height:height as f32,y:0.};
        menu.paint(&plan);
        return s.finish()&&bitmap(&s)
    }
    false
}
