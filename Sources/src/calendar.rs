// Tars - Calendrier, météo et astronomie - 01/01/2027 - Nicolas Richard
impl Panel<'_>{
    fn time(&self){
        let(p,c,f)=(self.p,self.c,self.f);
        self.head(p.name(CLOCK),"");
        self.pair(27.,p.t("Heure locale","Local time"),&p.clock(true,0),c.ink);
        self.pair(49.,"UTC",&p.clock(false,0),c.ink);
        if p[Zone]!=0{self.pair(71.,&format!("UTC {:+}",p[Zone]),&p.clock(false,p[Zone]),c.ink);}
        self.pair(if p[Zone]==0{71.}else{93.},p.t("Durée d’activité","Uptime"),&duration(p,f.uptime),c.ink);
    }
    fn calendar(&mut self){
        let(s,p,c,w,y)=(self.s,self.p,self.c,self.w-40.,self.y);
        let mut t=SYSTEMTIME::default();unsafe{GetLocalTime(&mut t)};
        let current=(t.wYear as i32*12+t.wMonth as i32-1+self.state.month).clamp(1900*12,9999*12+11);
        let(year,month)=(current/12,current%12+1);
        let months=if p.on(Language){["January","February","March","April","May","June","July","August","September","October","November","December"]}
            else{["Janvier","Février","Mars","Avril","Mai","Juin","Juillet","Août","Septembre","Octobre","Novembre","Décembre"]};
        let days=if p.on(Language){["Mon","Tue","Wed","Thu","Fri","Sat","Sun"]}else{["Lu","Ma","Me","Je","Ve","Sa","Di"]};
        let offset=weekday(year,month,1);
        self.region(14.,y+5.,32.,32.,Action::Month(-1),5.);
        self.region(self.w-46.,y+5.,32.,32.,Action::Month(1),5.);
        self.region(48.,y+5.,self.w-96.,32.,Action::ResetMonth,5.);
        s.icon("\u{e76b}",14.,y+5.,32.,32.,c.ink,13.);
        s.icon("\u{e76c}",self.w-46.,y+5.,32.,32.,c.ink,13.);
        s.label(&format!("{}  {year}",months[(month-1)as usize]),48.,y+5.,self.w-96.,32.,c.ink,15.,Center,true);
        let cell=w/7.;
        for(i,name)in days.into_iter().enumerate(){s.label(name,20.+cell*i as f32,y+42.,cell,21.,c.muted,12.,Center,true);}
        for day in 1..=days_in_month(year,month){
            let i=day-1+offset;
            let x=20.+cell*(i%7)as f32;let yy=y+67.+(i/7)as f32*32.;
            let current=self.state.month==0&&day==t.wDay as i32;
            if current{s.dot(x+cell/2.,yy+15.,14.,c.selected);}
            s.label(&day.to_string(),x,yy,cell,30.,if current{c.positive}else if i%7>=5{c.muted}else{c.ink},13.,Center,current);
        }
    }
    fn shortcut(&self,m:usize){
        let(s,p,c,f,y,w)=(self.s,self.p,self.c,self.f,self.y,self.w);
        let value=match m{
            DISK=>f.disk_pct(p),
            NET=>format!("↑ {}   ↓ {}",p.speed(f.tx,true),p.speed(f.rx,true)),
            POWER if f.battery<0.=>p.t("Secteur","AC power").into(),
            WEATHER=>self.online.weather.as_ref().map(|v|degrees(p,v.temp)).unwrap_or_default(),
            CLOCK=>p.clock(true,0),ASTRO=>p.pct(moon()),SENSOR=>p.degree(f.temp),
            _=>p.pct(f.metric(m,p)),
        };
        s.label(if m==DISK{if p.on(Activity){p.t("Activité","Activity")}else{p.t("Espace occupé","Used space")}}else{f.title(m,p)},20.,y,if m==NET{70.}else{130.},44.,c.ink,13.,Left,true);
        if matches!(m,CPU|RAM|GPU|DISK){plot(s,c,self.hist,Plot::Module(m),60,126.,y+10.,72.,24.,true,0);}
        let start=if m==NET{90.}else{148.};
        s.label(&value,start,y,w-start-40.,44.,c.ink,if m==NET{12.}else{13.},Right,true);
        s.icon("\u{e76c}",w-35.,y,20.,44.,c.muted,10.);
    }
    fn sky(&self,b:Block){
        let(s,p,c,y,w)=(self.s,self.p,self.c,self.y,self.w-40.);
        if b==Block::Sky{
            let phase=phase();
            self.head(p.t("Lune","Moon"),"");
            let name=match ((phase*8.+0.5)as u32)%8{
                0=>p.t("Nouvelle lune","New moon"),1=>p.t("Premier croissant","Waxing crescent"),
                2=>p.t("Premier quartier","First quarter"),3=>p.t("Gibbeuse croissante","Waxing gibbous"),
                4=>p.t("Pleine lune","Full moon"),5=>p.t("Gibbeuse décroissante","Waning gibbous"),
                6=>p.t("Dernier quartier","Last quarter"),_=>p.t("Dernier croissant","Waning crescent")
            };
            s.label(&p.pct(moon()),20.,y+33.,w-96.,44.,c.ink,30.,Left,true);
            s.label(name,20.,y+80.,w-90.,28.,c.muted,14.,Left,false);
            let x=w-36.;let cy=y+65.;
            s.dot(x,cy,40.,c.track);
            let k=(std::f64::consts::TAU*phase).cos()as f32;
            for i in -80..80{
                let dy=i as f32*0.5+0.25;let dx=(1600.-dy*dy).sqrt();
                s.fill(if phase<0.5{x+k*dx}else{x-dx},cy+dy-0.25,dx*(1.-k),0.66,c.ink,0.);
            }
            return
        }
        let Some(v)=self.online.weather.as_ref()else{return};
        let condition=|code:i32|match code{
            0=>p.t("Dégagé","Clear"),1|2=>p.t("Éclaircies","Partly cloudy"),3=>p.t("Nuageux","Cloudy"),
            45|48=>p.t("Brouillard","Fog"),51..=57=>p.t("Bruine","Drizzle"),61..=67=>p.t("Pluie","Rain"),
            71..=77|85|86=>p.t("Neige","Snow"),80..=82=>p.t("Averses","Showers"),95..=99=>p.t("Orage","Thunderstorms"),_=>"—"
        };
        let icon=|x:f32,cy:f32,code:i32,night:bool|{
            let ink=if c.dark{c.ink}else{c.muted};
            if (0..=2).contains(&code){
                let dx=x-if code>0{5.}else{0.};let dy=cy-if code>0{4.}else{0.};
                if night{s.icon("\u{e708}",dx-11.,dy-11.,22.,22.,ink,17.);}
                else{
                    s.dot(dx,dy,5.3,c.amber);
                    for i in 0..8{let a=i as f32*std::f32::consts::FRAC_PI_4;
                        s.dot(dx+8.5*a.cos(),dy+8.5*a.sin(),1.1,c.amber);}
                }
            }
            if code!=0{
                let dy=cy+if code>=51{-3.}else{2.};
                s.dot(x-6.,dy+1.,4.6,ink);s.dot(x,dy-1.,6.6,ink);s.dot(x+6.5,dy+1.,4.6,ink);
                s.fill(x-6.,dy,12.,5.6,ink,0.);
                if matches!(code,45|48){s.fill(x-9.,dy+8.,18.,1.5,ink,0.7);}
                if code>=51{
                    for i in -1..=1{let a=x+i as f32*6.;
                        if matches!(code,71..=77|85|86){s.dot(a,cy+7.,1.7,ink);}
                        else{s.trace(&[(a-1.,cy+9.),(a+1.,cy+5.)],cy+9.,if code>=95{c.amber}else{c.blue},0.,1.7,None);}
                    }
                }
            }
        };
        let at=v.at.get(11..).unwrap_or("");
        let night=|t:&str|t<v.sunrise.as_str()||t>=v.sunset.as_str();
        match b{
            Block::Forecast=>{
                let name=if v.city.is_empty(){p.name(WEATHER)}else{v.city.as_str()};
                s.label(name,20.,y+9.,w-40.,28.,c.ink,18.,Left,true);
                icon(w+5.,y+23.,v.code,night(at));
                s.label(&degrees(p,v.temp),18.,y+34.,w*0.42,63.,c.ink,45.,Left,false);
                s.label(condition(v.code),20.+w*0.4,y+38.,w*0.6,24.,c.ink,15.,Right,true);
                if let Some((_,lo,hi,_))=v.days.first(){
                    s.label(&format!("↑ {}   ↓ {}",degrees(p,*hi),degrees(p,*lo)),20.+w*0.4,y+62.,w*0.6,24.,c.ink,14.,Right,true);
                }
                s.fill(20.,y+97.,w,1.,c.line,0.);
                s.label(&format!("{}  {}",p.t("Ressenti","Feels like"),degrees(p,v.feels)),20.,y+103.,w*0.5,32.,c.muted,13.,Left,false);
                let note=if self.online.failed_weather{p.t("Indisponible","Unavailable").into()}
                    else{v.rain_label(p).unwrap_or_else(||if v.rain_hours>=24{p.t("Pas de pluie","No rain").into()}else{format!("{} km/h",p.num(v.wind,0))})};
                s.label(&note,20.+w*0.5,y+103.,w*0.5,32.,c.blue,13.,Right,true);
                let wind=if v.gust>v.wind{format!("{} {:.0}   {} {:.0} km/h",p.t("Vent","Wind"),v.wind,p.t("Rafales","Gusts"),v.gust)}else{format!("{} {:.0} km/h",p.t("Vent","Wind"),v.wind)};
                s.label(&wind,20.,y+133.,w-63.,24.,if v.gust>=60.{c.amber}else{c.muted},12.5,Left,true);
                if v.uv_now>=0.{s.label(&format!("UV {:.0}",v.uv_now),20.+w-62.,y+133.,62.,24.,c.ink,13.,Right,true);}
            }
            Block::Hours=>{
                let ww=w/6.;let mut col=0;
                let mut events=[(&v.sunrise,true),(&v.sunset,false)].into_iter().filter(|(t,_)|t.len()==5&&t.as_str()>at).peekable();
                for(i,(hour,temp,_))in v.hours.iter().take(6).enumerate(){
                    if col>=6{break;}
                    if let Some(&(t,rise))=events.peek(){
                        if t<=hour||hour.as_str()<at{
                            let x=20.+ww*col as f32;
                            s.label(t,x,y+7.,ww,20.,c.muted,12.,Center,true);
                            s.dot(x+ww/2.,y+46.,7.,c.amber);s.fill(x+ww/2.-10.,y+46.,20.,9.,c.card,0.);
                            s.fill(x+ww/2.-11.,y+46.,22.,1.6,c.ink,0.8);
                            s.label(if rise{p.t("Lever","Sunrise")}else{p.t("Coucher","Sunset")},x,y+57.,ww,24.,c.ink,10.5,Center,true);
                            events.next();col+=1;if col>=6{break;}
                            if hour==t{continue;}
                        }
                    }
                    let x=20.+ww*col as f32;col+=1;
                    s.label(hour,x,y+7.,ww,20.,c.muted,12.,Center,true);
                    icon(x+ww/2.,y+41.,v.hourly_codes.get(i).copied().unwrap_or(3),night(hour));
                    s.label(&degrees(p,*temp),x,y+57.,ww,24.,c.ink,14.,Center,true);
                }
            }
            Block::Days=>{
                s.label(p.t("Températures","Temperatures"),20.,y+6.,102.,20.,c.muted,12.,Left,true);
                s.label("Min",118.,y+6.,24.,20.,c.muted,12.,Right,true);
                s.label("Max",w-21.,y+6.,41.,20.,c.muted,12.,Right,true);
                let days=v.days.iter().enumerate().skip(1).take(5);
                let min=days.clone().map(|(_,d)|d.1).fold(f64::INFINITY,f64::min);
                let max=days.clone().map(|(_,d)|d.2).fold(f64::NEG_INFINITY,f64::max);
                let len=w-179.;
                for(i,(date,lo,hi,_))in days{
                    let top=y+28.+(i-1)as f32*34.;
                    s.label(day_short(p,date),20.,top,48.,34.,c.ink,14.,Left,true);
                    icon(89.,top+16.,v.daily_codes.get(i).copied().unwrap_or(3),false);
                    s.label(&degrees(p,*lo),102.,top,40.,34.,c.muted,14.,Right,true);
                    s.fill(152.,top+14.,len,6.,c.track,3.);
                    let scale=(len-6.)/(max-min).max(1.)as f32;
                    s.fill(152.+(*lo-min)as f32*scale,top+14.,6.+(*hi-*lo).max(0.)as f32*scale,6.,c.blue,3.);
                    s.label(&degrees(p,*hi),w-21.,top,41.,34.,c.ink,14.,Right,true);
                }
            }
            Block::Light=>{
                let minutes=|s:&str|{let(h,m)=s.split_once(':')?;let n=h.parse::<u32>().ok()?*60+m.parse::<u32>().ok()?;(n<1440).then_some(n as f32)};
                let (Some(a),Some(b),Some(t))=(minutes(&v.sunrise),minutes(&v.sunset),minutes(at))else{
                    self.head(p.t("Soleil","Sun"),"—");return
                };
                if b<=a{return;}
                let dark=night(at);
                let next=if t<a{&v.sunrise}else if t<b{&v.sunset}else{&v.tomorrow_sunrise};
                let moon=c.secondary();
                let (phase,ink)=if dark{(p.t("Nuit","Night"),moon)}else{(p.t("Jour","Day"),c.amber)};
                let dial=|x:f32,cy:f32,r:f32,is_night:bool|{
                    if is_night{
                        s.dot(x,cy,r,moon);s.dot(x+r*0.42,cy-r*0.35,r*0.88,c.card);
                        s.dot(x+r*0.66,cy-r*0.6,r*0.14,moon);
                    }else{
                        s.dot(x,cy,r*0.62,c.amber);
                        for i in 0..8{let m=i as f32*std::f32::consts::FRAC_PI_4;
                            s.dot(x+m.cos()*r,cy+m.sin()*r,r*0.12,c.amber);}
                    }
                };
                dial(33.,y+28.,11.5,dark);
                s.label(phase,55.,y+6.,w-103.,25.,c.ink,18.,Left,true);
                if minutes(next).is_some(){
                    s.label(&format!("{} {next}",p.t("Jusqu’à","Until")),55.,y+29.,w-103.,18.,c.muted,12.,Left,false);
                }
                if v.uv>=0.{s.label(&format!("UV max  {:.0}",v.uv),20.+w-82.,y+11.,82.,24.,c.muted,12.,Right,true);}
                let arc=|m:f32|{
                    let q=if m<a{(m-a)/a.max(1.)*0.5}else if m>b{1.+(m-b)/(1440.-b)*0.5}else{(m-a)/(b-a)};
                    (20.+w*m/1440.,y+95.-26.*(q*std::f32::consts::PI).sin())
                };
                let horizon=y+95.;
                s.fill(20.,horizon,w,1.,c.track,0.);
                for (start,end,color) in [(0.,a,moon),(a,b,c.amber),(b,1440.,moon)]{
                    let n=(((end-start)/15.).ceil()as usize).max(4);
                    let pts:Vec<_>=(0..=n).map(|i|arc(start+(end-start)*i as f32/n as f32)).collect();
                    s.trace(&pts,horizon,color,0.12,2.4,None);
                }
                let marks=solar_labels(arc(a).0,arc(b).0,w);
                for ((m,up,time),cx) in [(a,true,&v.sunrise),(b,false,&v.sunset)].into_iter().zip(marks){
                    let x=arc(m).0;
                    s.trace(&[(x,horizon+4.),(x,horizon+11.),(cx,horizon+24.)],horizon+24.,c.muted,0.,1.,None);
                    s.dot(x,horizon,3.,c.amber);
                    let (u,h)=(cx-23.,y+136.);
                    s.dot(u,h,5.5,c.amber);s.fill(u-6.,h,12.,6.,c.card,0.);
                    s.fill(u-9.,h,18.,1.5,c.amber,0.75);
                    let dir=if up{-1.}else{1.};let yy=h-10.;
                    s.trace(&[(u-2.8,yy-dir),(u,yy+dir*1.6),(u+2.8,yy-dir)],yy,c.amber,0.,1.5,None);
                    s.label(time,cx-8.,y+121.,48.,23.,c.ink,14.,Left,true);
                }
                let (x,cy)=arc(t);
                s.dot(x,cy,6.4,c.card);s.dot(x,cy,4.7,ink);
                let day=(b-a) as u32;
                let night=minutes(&v.tomorrow_sunrise).map(|r|(1440.-b+r)as u32);
                if let Some(duration)=night{
                    let split=w*day as f32/(day+duration)as f32;
                    s.fill(20.,y+150.,(split-1.).max(0.),3.,c.amber,1.5);
                    s.fill(20.+split+1.,y+150.,(w-split-1.).max(0.),3.,moon,1.5);
                }
                s.label(&format!("{}  {}",p.t("Jour","Day"),solar_duration(day)),20.,y+156.,w*0.5,23.,c.ink,12.5,Left,true);
                if let Some(n)=night{
                    s.label(&format!("{}  {}",p.t("Nuit","Night"),solar_duration(n)),20.+w*0.5,y+156.,w*0.5,23.,c.ink,12.5,Right,true);
                }
            }
            _=>{}
        }
    }
}
// Garder les deux repères lisibles même lorsque le jour ne dure que quelques heures.
fn solar_duration(minutes:u32)->String{format!("{:02}:{:02}",minutes/60,minutes%60)}
fn solar_labels(rise:f32,set:f32,width:f32)->[f32;2]{
    let first=20.+52.;
    let last=20.+width-52.;
    let (a,b)=(rise.max(first),set.min(last));
    if b-a>=108.{return [a,b];}
    let mid=((rise+set)*0.5).clamp(first+54.,last-54.);
    [mid-54.,mid+54.]
}
fn days_in_month(y:i32,m:i32)->i32{
    match m{2=>28+i32::from(y%4==0&&(y%100!=0||y%400==0)),4|6|9|11=>30,_=>31}
}
fn weekday(y:i32,m:i32,d:i32)->i32{
    let y=y-i32::from(m<3);
    (y+y/4-y/100+y/400+[0,3,2,5,0,3,5,1,4,6,2,4][(m-1)as usize]+d+6).rem_euclid(7)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn solar_clock_uses_two_digits(){
        assert_eq!(solar_duration(525),"08:45");
        assert_eq!(solar_duration(915),"15:15");
        assert_eq!(solar_duration(5),"00:05");
    }
    #[test]fn solar_events_stay_on_the_chart(){
        assert_eq!(solar_labels(120.,240.,300.),[120.,240.]);
        for w in [276.,300.]{for (rise,set) in [(21.,33.),(160.,161.),(w,w+18.),(20.,w+20.)]{
            let [a,b]=solar_labels(rise,set,w);
            assert!(a>=72.&&b<=w-32.&&b-a>=108.);
        }}
    }
    #[test]fn dates(){assert_eq!(days_in_month(2000,2),29);assert_eq!(days_in_month(2100,2),28);assert_eq!(weekday(2026,12,28),0);}
    #[test]fn tile_drag_keeps_pointer_and_respects_bounds(){
        let mut d=Lift{src:0,start:(20.,75.),offset:63.,top:12.,active:false,dest:None};
        let targets=[((12.,105.),0),((113.,203.),1)];
        d.update((21.,77.),(4.,4.),&targets,316.,208.);
        assert!(!d.active);
        d.update((288.,142.),(4.,4.),&targets,316.,208.);
        assert!(d.active);assert_eq!(d.dest,Some(1));assert_eq!(d.top,79.);
        d.update((318.,142.),(4.,4.),&targets,316.,208.);assert_eq!(d.dest,None);
        d.update((80.,218.),(4.,4.),&targets,316.,208.);assert_eq!(d.dest,None);
    }
    #[test]fn every_tile_has_a_unique_stable_position(){
        let(mut p,mut f,_,o)=crate::checks::fixture(false,false);
        for k in [GpuFreq,Cores,Summary,Activity,Speed,LoadAvg]{p[k]=1;}
        f.raw.disks[25]=200.;
        for m in 0..COUNT{
            let targets=Plan::new(m,&p,&f,&o).targets(m,0);
            let mut ids=targets.iter().map(|t|t.1).collect::<Vec<_>>();
            ids.sort();ids.dedup();assert_eq!(ids.len(),targets.len());
            if targets.len()>1{
                let src=targets[0].1;let dst=targets.last().unwrap().1;
                p.move_tile(m,src,dst);
                assert_eq!(Plan::new(m,&p,&f,&o).targets(m,0).last().unwrap().1,src);
            }
        }
    }
    #[test]fn removed_tiles_reflow_and_restore(){
        let mut p=Prefs::default();let f=Frame::default();let o=Online::default();
        for menu in [CPU,RAM,GPU,ALL]{
            let original=Plan::new(menu,&p,&f,&o);let id=original.targets(menu,0)[0].1;p.remove(menu,id);
            let plan=Plan::new(menu,&p,&f,&o);
            assert!(plan.height<original.height);assert_eq!(plan.blocks[0].1,12);
            assert!(p.restore_tiles(menu));assert_eq!(Plan::new(menu,&p,&f,&o).height,original.height);
        }
    }
    #[test]fn plans(){
        for en in [true,false]{for empty in [true,false]{
            let(p,f,_,o)=crate::checks::fixture(en,empty);
            for m in 0..COUNT{
                let b=Plan::new(m,&p,&f,&o);assert!(!b.blocks.is_empty());
                let mut last=0;
                for (_,top,h)in b.blocks{assert!(top>=last+8);last=top+h;}
                assert_eq!(b.height,last+FOOT+4);
            }
        }}
    }
}
