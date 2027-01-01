// Tars - Courbes, jauges et indicateurs - 01/01/2027 - Nicolas Richard
use crate::{model::*,draw::*,strip::*,online::*};
use windows_sys::Win32::{Foundation::SYSTEMTIME,System::SystemInformation::GetLocalTime};

pub fn meter(s:&Surface,c:&Theme,x:f32,y:f32,w:f32,h:f32,v:f64,ink:u32){
    let h=h.max(2.);s.fill(x,y,w,h,c.track,h*0.5);
    if v>0.{let len=(w*(v.min(100.)as f32)*0.01).max(1.);s.fill(x,y,len,h,ink,h.min(len)*0.5);}
}
pub fn ring(s:&Surface,c:&Theme,x:f32,y:f32,r:f32,v:f64,ink:u32,caption:&str,sub:&str){
    let weight=if r>=30.{5.}else{3.};
    s.arc(x,y,r,weight,0.,1.,c.track);
    if v>0.{s.arc(x,y,r,weight,0.,(v as f32*0.01).min(1.),ink);}
    let w=2.*r-5.;
    if sub.is_empty(){
        s.label(caption,x-w/2.,y-10.,w,20.,c.ink,if r>24.{13.}else{11.},Center,true);
    }else{
        s.label(caption,x-w/2.,y-16.,w,20.,c.ink,if r>31.{16.}else{13.},Center,true);
        s.label(sub,x-w/2.,y+2.,w,16.,c.muted,10.5,Center,true);
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Plot {Module(usize),Drive(usize),Io(usize)}
impl Plot{
    pub fn channels(self,item:&Point)->(f32,f32){
        match self{
            Plot::Module(id)=>item.stats[id],
            Plot::Drive(i)|Plot::Io(i)=>{
                let Some(&(_,busy,r,w))=item.disks.iter().find(|d|d.0==i)else{return(-1.,-1.)};
                if matches!(self,Plot::Drive(_)){(busy,-1.)}else{(r,w)}
            }
        }
    }
    fn duplex(self)->bool{matches!(self,Plot::Module(NET)|Plot::Io(_))}
}
// Preserve narrow peaks when several observations fall on the same display pixel.
// The reverse traversal skips all samples older than the chosen interval.
// Avant la première fenêtre complète, la courbe part du bord gauche.
pub fn plot_end(h:&History,seconds:u64)->u64{
    let start=h.front().map_or(0,|p|p.ms);
    let last=h.back().map_or(0,|p|p.ms);
    last.max(start.saturating_add(seconds.max(1)*1000))
}
fn series(h:&History,plot:Plot,seconds:u64,n:usize)->Vec<(usize,f32,f32)>{
    let end=plot_end(h,seconds);
    let duration=seconds.max(1)*1000;
    let mut pts:Vec<(usize,f32,f32)>=Vec::with_capacity(n.min(h.len())+1);
    for item in h.iter().rev(){
        let ago=end.saturating_sub(item.ms);
        if ago>duration{break;}
        let col=n-((ago*n as u64+duration/2)/duration)as usize;
        let (a,b)=plot.channels(item);
        if a<0.&&b<0.{continue;}
        if let Some(last)=pts.last_mut().filter(|v|v.0==col){last.1=last.1.max(a);last.2=last.2.max(b);}
        else{pts.push((col,a,b));}
    }
    pts.reverse();pts
}
pub fn plot(s:&Surface,c:&Theme,h:&History,plot:Plot,seconds:u64,x:f32,y:f32,w:f32,height:f32,mini:bool,style:i32){
    if height<5.||w<5.{return;}
    let n=(s.scale*(w-2.)).round().max(2.)as usize;
    let pts=series(h,plot,seconds,n);
    let duplex=plot.duplex();
    let mut ceiling=100f32;
    if duplex{
        ceiling=pts.iter().map(|&(_,a,b)|a.max(b)).fold(1024.,f32::max)*1.04;
    }else if matches!(plot,Plot::Module(SENSOR)){ceiling=120.;}
    let work=if duplex&&style!=1{(height-4.)*0.5}else{height-4.};
    let base=y+2.+work;
    let primary=if mini&&matches!(plot,Plot::Module(CPU)){strip_ink(c)}
        else if !duplex&&c.colors{c.green}else{c.blue};
    if !mini{
        for tick in [0.,0.5,1.]{s.fill(x,y+2.+(height-4.)*tick,w,1./s.scale,c.line,0.);}
    }else if duplex&&style!=1{s.opacity(x,base,w,1./s.scale,c.ink,0.,0.35);}
    if pts.is_empty(){return}
    let mut points=Vec::with_capacity(pts.len());
    let weight=if mini{1.45}else{2.};
    s.clip(x-1.,y-1.,w+2.,height+2.);
    for second in [false,true]{
        if second&&!duplex&&!matches!(plot,Plot::Module(SENSOR)){break;}
        let bottom=base+if second&&duplex&&style==2{work}else{0.};
        points.clear();
        let mut high=None;
        for &(col,a,b) in &pts{
            let v=if second{b}else{a};if v<0.{continue;}
            let dx=x+1.+col as f32*(w-2.)/n as f32;
            let dy=bottom-(v/ceiling).clamp(0.,1.)*work*if second&&duplex&&style==0{-1.}else{1.};
            if v>=100.&&!duplex{high=Some((dx,dy));}
            points.push((dx,dy));
        }
        let line=if second{c.secondary()}else{primary};
        let zones=if !(mini&&matches!(plot,Plot::Module(CPU)))&&!duplex&&c.colors&&!matches!(plot,Plot::Module(SENSOR)){
            let boundary=|max:f64|bottom-((max+0.5)/100.)as f32*work;
            Some((boundary(LOAD_GREEN_MAX),boundary(LOAD_AMBER_MAX),c.amber,c.red))
        }else{None};
        s.trace(&points,bottom,line,if mini{0.20}else{0.115},weight,zones);
        if let Some((x,y))=high{
            if zones.is_some(){s.dot(x,y,if mini{1.6}else{2.6},c.red);}
        }
        if !mini{if let Some(&(x,y))=points.last(){
            let col=if zones.is_some(){c.status(((bottom-y)/work*100.)as f64)}else{line};
            s.dot(x,y,2.4,col);
        }}
    }
    s.unclip();
}
#[cfg(test)]
pub fn peak(h:&History,id:Plot,seconds:u64)->f64{
    let Some(last)=h.back()else{return -1.};
    h.iter().rev().take_while(|r|last.ms.saturating_sub(r.ms)<=seconds*1000)
        .map(|r|id.channels(r).0 as f64).fold(-1.,f64::max)
}
fn local_day(p:&Prefs)->String{
    let mut t=SYSTEMTIME::default();unsafe{GetLocalTime(&mut t)};
    if p.on(Language){format!("{:02}/{:02}",t.wMonth,t.wDay)}else{format!("{:02}/{:02}",t.wDay,t.wMonth)}
}
pub fn description(p:&Prefs,f:&Frame,online:&Online,id:usize)->String{
    let value=match id{
        DISK=>format!("{}  {}",if p.on(Activity){p.t("Activité","Activity")}else{p.t("Espace occupé","Space used")},f.disk_pct(p)),
        NET=>format!("↑ {}   ↓ {}",p.speed(f.tx,true),p.speed(f.rx,true)),
        SENSOR=>[(p.on(CpuTemp),f.ct,"CPU"),(p.on(GpuTemp),f.temp,"GPU")].into_iter()
            .filter(|(on,temp,_)|*on&&*temp>0.).map(|(_,temp,chip)|format!("{chip} {}",p.degree(temp))).collect::<Vec<_>>().join("   "),
        POWER if f.battery<0.=>p.t("Secteur","AC power").into(),
        CLOCK=>p.clock(true,0),
        WEATHER=>online.weather.as_ref().map(|v|degrees(p,v.temp)).unwrap_or_default(),
        ASTRO=>p.pct(moon()),ALL=>format!("CPU {}   RAM {}",p.pct(f.cpu),p.pct(f.mem())),
        _=>p.pct(f.metric(id,p)),
    };
    format!("{}   {value}",f.title(id,p))
}
#[derive(Default,Copy,Clone,PartialEq,Eq)]
pub struct Gesture{
    pub slide:Option<i32>,pub hot:Option<usize>,pub down:Option<usize>,pub focus:Option<usize>,pub target:Option<usize>
}
fn strip_ink(c:&Theme)->u32{
    if c.high{c.ink}else if c.dark{0xffffff}else{0x10131a}
}
pub fn uv_color(c:&Theme,uv:f64,neutral:u32)->u32{
    if c.high||c.amber==c.ink||uv<0.{return neutral;}
    match uv.round() as u32{
        0=>neutral,1..=2=>c.green,3..=5=>if c.dark{0xffda62}else{0x805800},
        6..=7=>c.amber,8..=10=>c.red,_=>if c.dark{0xff92d4}else{0x9b005a}
    }
}
pub fn gust_marker(s:&Surface,x:f32,y:f32,ink:u32){
    let pts=[(x-5.,y+4.),(x,y-5.),(x+5.,y+4.),(x-5.,y+4.)];
    for edge in pts.windows(2){s.segment(edge[0],edge[1],ink,1.15);}
    s.fill(x-0.65,y-1.6,1.3,2.7,ink,0.6);s.dot(x,y+2.3,0.7,ink);
}
fn breeze(s:&Surface,x:f32,y:f32,color:u32){
    for (dy,len,bend) in [(-2.7f32,1.,-3.1),(0.,5.,-3.6),(2.7,2.4,3.2)]{
        let b=y+dy;let a=x+len;
        s.segment((x-5.8+dy.abs()*0.6,b),(a,b),color,1.25);
        s.glyph_path((a,b),&[[a+2.6,b,a+1.6,b+bend*1.6,a-0.8,b+bend]],color,1.25);
    }
}
fn crescent(s:&Surface,a:f32,b:f32,k:f32,color:u32){
    let pt=|dx:f32,dy:f32|(a+dx*k,b+dy*k);
    let curve=|x1,y1,x2,y2,x3,y3|[a+x1*k,b+y1*k,a+x2*k,b+y2*k,a+x3*k,b+y3*k];
    s.glyph_path(pt(0.,-5.),&[
        curve(-3.9,-4.9,-6.2,-0.5,-4.2,2.7),
        curve(-2.,6.3,3.7,5.6,4.9,1.6),
        curve(0.8,2.8,-2.5,-1.7,0.,-5.)
    ],color,0.);
}
fn flake(s:&Surface,x:f32,y:f32,k:f32,color:u32){
    for n in 0..6{
        let (u,v)=(n as f32*std::f32::consts::PI/3.).sin_cos();
        let pt=|a:f32,b:f32|(x+(u*a-v*b)*k,y+(v*a+u*b)*k);
        s.segment((x,y),pt(7.7,0.),color,(1.28*k).max(1.15));
        for b in [-2.4,2.4]{s.segment(pt(3.75,0.),pt(5.85,b),color,(1.14*k).max(1.));}
    }
}
pub fn weather_symbol(s:&Surface,x:f32,y:f32,code:i32,night:bool,ink:u32,accent:u32,k:f32){
    let cloudy=code!=0;
    let wet=code>=51;
    let snow=matches!(code,71..=77|85|86);
    if snow{
        let tiny=k<1.15;
        if night{crescent(s,x-5.8*k,y-4.2*k,0.82*k,accent);}
        flake(s,x+if night{2.1*k}else{0.},y+if night{1.35*k}else{0.},
            k*if night{0.87}else if tiny{1.0}else{1.12},ink);
        return;
    }
    if night||code<=2{
        let (a,b)=if cloudy{(x-4.6*k,y-3.4*k)}else{(x,y)};
        if night{crescent(s,a,b,if cloudy{k}else{k*1.35},accent);}
        else{
            s.dot(a,b,3.*k,accent);
            for j in 0..8{let t=j as f32*std::f32::consts::FRAC_PI_4;s.dot(a+5.*k*t.cos(),b+5.*k*t.sin(),0.74*k,accent);}
        }
    }
    if !cloudy{return;}
    let x=x+if night||code<=2{1.6*k}else{0.};
    let b=y+if wet||matches!(code,45|48){-0.8*k}else{1.8*k};
    s.dot(x-3.6*k,b,2.7*k,ink);s.dot(x,b-1.1*k,3.8*k,ink);s.dot(x+3.6*k,b+0.15*k,2.55*k,ink);
    s.fill(x-3.6*k,b,7.2*k,2.7*k,ink,0.);
    if wet{
        for j in [-1.,0.,1.]{
            let dx=x+j*4.3*k;let dy=y+if j==0.{5.8*k}else{4.6*k};
            s.segment((dx+0.6*k,dy-1.45*k),(dx-0.6*k,dy+1.05*k),accent,1.25*k);
        }
    }else if matches!(code,45|48){
        for dy in [3.8,6.]{s.fill(x-5.*k,y+dy*k,10.*k,k,ink,0.5*k);}
    }
}
fn sky_symbol(s:&Surface,x:f32,y:f32,code:i32,night:bool,ink:u32){
    weather_symbol(s,x,y,code,night,ink,if night{mix(ink,0x9272ff,50)}else{ink},0.96);
}
pub fn strip(s:&Surface,c:&Theme,l:&Layout,p:&Prefs,f:&Frame,h:&History,online:&Online,state:Gesture){
    let full=s.height as f32/s.scale;let mid=full*0.5;
    let normal=strip_ink(c);
    let floating=state.down.filter(|_|state.slide.is_some());
    let order=(0..l.cells.len()).filter(|i|Some(*i)!=floating).chain(floating);
    for i in order{
        let cell=&l.cells[i];
        let (mut x,w,m)=(cell.x as f32,cell.w as f32,cell.id);
        if floating==Some(i){
            let limit=(s.width as f32/s.scale-w).max(0.);
            x=(x+state.slide.unwrap_or(0)as f32/s.scale).clamp(0.,limit);
            s.opacity(x,1.,w,full-2.,c.bg,5.,0.97);
        }
        let target=state.target==Some(i);
        if target&&floating!=Some(i){
            let edge=if state.down.is_some_and(|from|from<i){x+w-4.}else{x+1.};
            s.fill(edge,4.,3.,full-8.,c.green,1.5);
        }
        if state.focus==Some(i)||target{s.stroke(x+1.,2.,w-2.,full-4.,normal,5.,1.);}
        let text=|v:&str,xx:f32,yy:f32,ww:f32,hh:f32,color:u32,size:f32,align:Align|
            s.legible(v,x+xx,mid+yy,ww,hh,color,size,align,c.dark);
        let compact=full<35.;
        let lh=if compact{14.}else{16.};
        let digits=if compact{11.5}else{12.5};
        match m{
            NET if l.mode!=2=>{
                for (j,(sign,v)) in [("↑",f.tx),("↓",f.rx)].into_iter().enumerate(){
                    let yy=(j as f32-1.)*lh;
                    text(sign,3.,yy,15.,lh,if j==0{c.blue}else{normal},14.,Center);
                    text(&p.speed(v,true),18.,yy,w-22.,lh,normal,digits-0.5,Right);
                }
            }
            CLOCK=>{
                text(&p.clock(true,0),1.,-lh,w-2.,lh,normal,digits,Center);
                text(&local_day(p),2.,0.,w-4.,lh,normal,digits-0.5,Center);
            }
            SENSOR if l.mode!=2=>{
                if w<69.||f.ct<0.||!p.on(CpuTemp){
                    text("Temp.",0.,-lh,w,lh,normal,11.,Center);
                    let gpu=p.on(GpuTemp)&&f.temp>0.;
                    text(&p.degree(if gpu{f.temp}else if p.on(CpuTemp){f.ct}else{-1.}),0.,0.,w,lh,if gpu{c.heat(f)}else{normal},digits,Center);
                }else{
                    text(&format!("CPU   {}",p.degree(f.ct)),0.,-lh,w,lh,normal,digits-1.,Center);
                    text(&format!("GPU   {}",p.degree(if p.on(GpuTemp){f.temp}else{-1.})),0.,0.,w,lh,normal,digits-1.,Center);
                }
            }
            WEATHER|ASTRO=>{
                if m==WEATHER{
                    if let Some(v)=online.weather.as_ref().filter(|_|!online.failed_weather){
                        let night=v.is_night(&v.clock());
                        let rain=p.on(RainNotice);
                        let detail=p.on(ShowWind)||p.on(ShowUv);
                        let temp=degrees(p,v.temp);
                        let wind=format!("{:.0}",if v.gust>=60.{v.gust}else{v.wind});
                        let uv=if v.uv_now>=0.{format!("{:.0}",v.uv_now)}else{"—".to_string()};
                        let gust=v.gust>=60.;
                        let wind_color=if gust{c.amber}else{normal};
                        let wind_row=|left:f32,top:f32|{
                            let symbol=x+left+5.;
                            if gust{gust_marker(s,symbol,mid+top+lh*0.5,wind_color);}
                            else{
                                let cy=mid+top+lh/2.;
                                breeze(s,symbol,cy,normal);
                            }
                            text(&format!("{wind} km/h"),left+12.,top,w-left-14.,lh,wind_color,10.,Right);
                        };
                        let uv_label=format!("UV {uv}");
                        let uv_ink=uv_color(c,v.uv_now,normal);
                        if rain{
                            sky_symbol(s,x+11.,mid-lh*0.5+0.5,v.code,night,normal);
                            text(&temp,21.,-lh,if detail{28.}else{w-21.},lh,normal,digits,Left);
                            let note=v.event(p,true).unwrap_or_else(||if v.rain_hours>=24{p.t("Pas de pluie","No rain").into()}else{"—".into()});
                            if p.on(ShowWind){wind_row(47.,-lh);}
                            else if p.on(ShowUv){text(&uv_label,48.,-lh,w-50.,lh,uv_ink,11.,Right);}
                            let both=p.on(ShowWind)&&p.on(ShowUv);
                            let space=if both{w-33.}else{w-2.};
                            if v.snow_next(){
                                flake(s,x+8.,mid+lh*0.5,0.82,normal);
                                text(note.split_once(' ').map_or(&note,|(_,when)|when),16.,0.,space-16.,lh,normal,10.5,Center);
                            }else{text(&note,1.,0.,space,lh,normal,if note.chars().count()>13{9.5}else{10.5},Center);}
                            if both{text(&uv_label,w-32.,0.,30.,lh,uv_ink,10.5,Right);}
                        }else{
                            let width=if detail{32.}else{w};
                            sky_symbol(s,x+width/2.,mid-lh*0.5,v.code,night,normal);
                            text(&temp,0.,0.,width,lh,normal,digits,Center);
                            if p.on(ShowWind){wind_row(width,if p.on(ShowUv){-lh}else{-lh/2.});}
                            if p.on(ShowUv){text(&uv_label,width,if p.on(ShowWind){0.}else{-lh/2.},w-width,lh,uv_ink,11.,Center);}
                        }
                        continue;
                    }
                }
                sky_symbol(s,x+w/2.,mid-lh/2.,0,m==ASTRO,normal);
                let value=if m==WEATHER{online.weather.as_ref().map(|v|degrees(p,v.temp)).unwrap_or_else(||p.t("Météo","Weather").into())}
                    else{p.small_pct(moon())};
                text(&value,0.,0.,w,lh,normal,if w<60.{10.5}else{digits-0.5},Center);
            }
            ALL if l.cells.len()>1=>{
                // The overview must not masquerade as a second CPU meter.
                for (i,dx,dy) in [(0,-8.,-8.),(1,1.,-8.),(2,-8.,1.),(3,1.,1.)]{
                    let left=x+w*0.5+dx;
                    if i==0{s.fill(left,mid+dy,7.,7.,c.blue,1.8);}
                    else{s.stroke(left+0.6,mid+dy+0.6,5.8,5.8,normal,1.2,1.25);}
                }
            }
            POWER if f.battery<0.=>{
                s.icon("\u{e945}",x,mid-lh,w,lh,normal,14.);
                text("AC",0.,0.,w,lh,normal,digits-1.,Center);
            }
            _=>{
                let id=if m==ALL{CPU}else{m};
                let v=f.metric(id,p);let color=if c.high{normal}else if id==CPU{c.status(v)}
                    else if c.colors&&v>33.{c.status(v)}else if c.colors&&v>=0.{c.blue}else{normal};
                if l.mode==2{plot(s,c,h,Plot::Module(id),60,x+5.,mid-11.,w-10.,22.,true,p[GraphStyle]);continue;}
                let name=match id{CPU=>"CPU",RAM=>"RAM",GPU=>"GPU",DISK=>if p.on(Activity){"I/O"}else{p.t("Occupé","Used")},_=>"BAT"};
                let numbers=if w<60.{w}else{45.};
                text(name,0.,-lh,numbers,lh,normal,if id==DISK{10.}else{11.},Center);
                if p.on(Percent)||m==ALL{text(&if id==DISK{f.disk_pct(p)}else{p.small_pct(v)},0.,-1.,numbers,lh+1.,color,digits+0.5,Center);}
                else if id==CPU{
                    s.arc(x+numbers/2.,mid+7.,5.8,2.,0.,1.,c.track);
                    if v>0.{s.arc(x+numbers/2.,mid+7.,5.8,2.,0.,v as f32/100.,normal);}
                }else{meter(s,c,x+7.,mid+5.,numbers-14.,5.,v,c.status(v));}
                if w>numbers+12.{
                    if matches!(m,RAM|POWER){
                        s.stroke(x+numbers,mid-11.,10.,22.,normal,2.8,1.);
                        let fill=(v.clamp(0.,100.)*0.18)as f32;
                        s.fill(x+numbers+2.,mid+9.-fill,6.,fill,c.status(v),1.);
                    }else{
                        let temp=m==GPU&&p.on(BarTemp)&&w>110.;
                        let graph=w-numbers-if temp{49.}else{6.};
                        plot(s,c,h,Plot::Module(id),60,x+numbers,mid-11.,graph,22.,true,p[GraphStyle]);
                        if temp{text(&p.degree(f.temp),w-47.,-10.,45.,20.,c.heat(f),11.5,Center);}
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn advancing_clock(){
        let mut f=Frame::default();let p=Prefs::default();let mut h=History::new();
        let columns=|h:&History|series(h,Plot::Module(CPU),60,240).last().unwrap().0;
        f.raw.cpu=20.;f.ms=500;record(&mut h,&f,&p);assert_eq!(columns(&h),0);
        f.ms+=1000;record(&mut h,&f,&p);assert_eq!(columns(&h),4);
        for _ in 0..61{f.ms+=1000;record(&mut h,&f,&p);}
        assert_eq!(columns(&h),240);assert_eq!(plot_end(&h,60),f.ms);
    }
    #[test]fn keeps_peaks(){
        let mut f=Frame::default();let p=Prefs::default();let mut h=History::new();
        for i in 0..400{f.ms=i*1000;f.raw.cpu=if i==341{100.}else{40.};record(&mut h,&f,&p);}
        let pts=series(&h,Plot::Module(CPU),60,10);
        assert!(pts.len()<=11);assert!(pts.iter().any(|pt|pt.1==100.));
        assert_eq!(peak(&h,Plot::Module(CPU),30),40.);assert_eq!(peak(&h,Plot::Module(CPU),60),100.);
    }
}
