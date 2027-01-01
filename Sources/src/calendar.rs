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
            let lit=if c.dark{0xffedc8}else{0xfff0cc};
            let shadow=if c.dark{0x404160}else{0x3e4263};
            s.dot(x,cy,42.,mix(c.card,c.secondary(),22));s.dot(x,cy,40.,shadow);
            let d=if phase<0.5{1.}else{-1.};
            let k=(std::f64::consts::TAU*phase).cos()as f32*d;
            let side=|scale:f32,sign:f32|[
                [x+22.09*scale,cy-40.*sign,x+40.*scale,cy-22.09*sign,x+40.*scale,cy],
                [x+40.*scale,cy+22.09*sign,x+22.09*scale,cy+40.*sign,x,cy+40.*sign]
            ];
            let outer=side(d,1.);let inner=side(k,-1.);
            s.glyph_path((x,cy-40.),&[outer[0],outer[1],inner[0],inner[1]],lit,0.);
            for (dx,dy,r) in [(-18.,-13.,7.),(8.,16.,6.),(19.,-8.,4.),(-16.,7.,3.),(2.,-26.,3.)]{
                s.opacity(x+dx-r,cy+dy-r,2.*r,2.*r,shadow,r,0.12);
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
            let accent=if night{c.secondary()}else if code>=51&&code<95{c.blue}else{c.amber};
            weather_symbol(s,x,cy,code,night,c.ink,accent,1.6);
        };
        let clock=v.clock();let at=clock.as_str();
        let night=|t:&str|v.is_night(t);
        match b{
            Block::Forecast=>{
                let name=if !v.city.is_empty(){v.city.as_str()}else if self.online.position(p).is_some(){p.t("Ma position","My location")}else{p.name(WEATHER)};
                s.label(name,20.,y+9.,w-40.,28.,c.ink,18.,Left,true);
                icon(w+5.,y+23.,v.code,night(at));
                s.label(&degrees(p,v.temp),18.,y+34.,w*0.42,63.,c.ink,45.,Left,false);
                s.label(condition(v.code),20.+w*0.4,y+38.,w*0.6,24.,c.ink,15.,Right,true);
                if let Some((_,lo,hi,_))=v.days.first(){
                    s.label(&format!("↑ {}   ↓ {}",degrees(p,*hi),degrees(p,*lo)),20.+w*0.4,y+62.,w*0.6,24.,c.ink,14.,Right,true);
                }
                s.fill(20.,y+97.,w,1.,c.line,0.);
                s.label(&format!("{}  {}",p.t("Ressenti","Feels like"),degrees(p,v.feels)),20.,y+103.,w*0.38,32.,c.muted,13.,Left,false);
                let note=if self.online.failed_weather{p.t("Indisponible","Unavailable").into()}
                    else{v.rain_label(p).unwrap_or_else(||if v.rain_hours>=24{p.t("Pas de pluie","No rain").into()}else{format!("{} km/h",p.num(v.wind,0))})};
                s.label(&note,20.+w*0.38,y+103.,w*0.62,32.,c.blue,12.5,Right,true);
                let strong=v.gust>=60.;
                let wind=if v.gust>v.wind{format!("{} {:.0} km/h    {} {:.0} km/h",p.t("Vent","Wind"),v.wind,p.t("Rafales","Gusts"),v.gust)}else{format!("{} {:.0} km/h",p.t("Vent","Wind"),v.wind)};
                let dx=if strong{gust_marker(s,26.,y+145.,c.amber);16.}else{0.};
                s.label(&wind,20.+dx,y+133.,w-dx,24.,if strong{c.amber}else{c.muted},12.,Left,true);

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
                    icon(x+ww/2.,y+41.,v.hourly_codes.get(i).copied().unwrap_or(3),v.day_flags.get(i).copied().flatten().map_or_else(||night(hour),|day|!day));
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
                let Some(t)=clock_minute(at)else{return};
                let now=if clock_minute(v.at.get(11..16).unwrap_or("")).is_some_and(|last|last-t>720){t+1440}else{t};
                let Some(&(_,a,b))=v.solar.iter().find(|r|r.0==now/1440)else{
                    self.head(p.t("Soleil","Sun"),"—");return
                };
                let dusk=c.secondary();let sun=c.amber;
                let x=|m:i32|20.+w*0.5+(m-now)as f32*w/1440.;
                let horizon=y+86.;
                let altitude=|m:i32|{
                    let (_,r,set)=v.solar.iter().find(|q|q.0==m.div_euclid(1440)).copied().unwrap_or((0,a,b));
                    let m=m.rem_euclid(1440)as f32;
                    let noon=(r+set)as f32*0.5;let half=(set-r)as f32*0.5;
                    let k=std::f32::consts::PI/720.;
                    let base=(half*k).cos();
                    let height=((m-noon)*k).cos()-base;
                    horizon-27.*height/(if height>0.{1.-base}else{1.+base}).max(0.35)
                };
                let dawn=p.t("Aube","Dawn");let rise=p.t("Lever","Sunrise");
                let set=p.t("Coucher","Sunset");let evening=p.t("Crépuscule","Dusk");
                let mut events=Vec::with_capacity(6);
                for &(day,r,sunset) in &v.solar{
                    let margin=v.latitude.and_then(|lat|civil_margin(lat,&v.at,day));
                    let mut mark=|m:i32,label:&str,color:u32|{
                        let n=1440*day+m;
                        if (-720..720).contains(&(n-now)){events.push((n,label.to_owned(),color));}
                    };
                    if let Some(span)=margin{mark(r-span,dawn,dusk);}
                    mark(r,rise,sun);mark(sunset,set,sun);
                    if let Some(span)=margin{mark(sunset+span,evening,dusk);}
                }
                events.sort_by_key(|e|e.0);
                s.label(p.t("Soleil","Sun"),20.,y+7.,90.,24.,c.ink,15.,Left,true);
                s.label(at,20.,y+7.,w,24.,c.ink,14.,Center,true);
                s.label("24 h",20.,y+7.,w,24.,c.muted,12.,Right,false);
                s.fill(20.,horizon,w,1.,c.track,0.);

                // Split at the actual horizon crossings. No vertical offset between markers and curve.
                let mut times:Vec<i32>=((now-720)..=(now+720)).step_by(12).collect();
                times.extend(events.iter().map(|e|e.0));times.sort_unstable();times.dedup();
                let mut pts=vec![];
                for &m in &times{
                    let point=(x(m),altitude(m));pts.push(point);
                    if (point.1-horizon).abs()<0.01||m==now+720{
                        if pts.len()>1{
                            let color=if pts[pts.len()/2].1<horizon{sun}else{dusk};
                            s.trace(&pts,horizon,color,0.10,2.,None);
                        }
                        pts.clear();pts.push(point);
                    }
                }
                // Place each caption beside its own crossing, on the clear side of the arc.
                for above in [true,false]{
                    let row:Vec<_>=events.iter().filter(|(_,name,_)|matches!(name.as_str(),n if n==rise||n==set)==above).collect();
                    let mut edge=20.;
                    for (i,&(ref m,ref name,ref color)) in row.iter().enumerate(){
                        let (u,v)=(x(*m),altitude(*m));
                        let left=name==rise||name==evening;
                        let width=if above{60.}else{72.};
                        let lim=20.+w-width*(row.len()-i)as f32;
                        let col=(u-if left{width*0.68}else{width*0.32}).max(edge).min(lim);
                        edge=col+width;
                        let top=if above{horizon-46.}else{horizon+17.};
                        // Solid background only under the text where the curve might intersect.
                        let base=mix(c.card,*color,4);
                        s.fill(col,top,width,33.,base,5.);
                        s.label(name,col,top,width,16.,*color,11.5,Center,true);
                        s.label(&solar_clock(*m),col,top+15.,width,17.,c.ink,12.5,Center,true);
                        s.dot(u,v,4.,c.card);s.dot(u,v,2.9,*color);
                    }
                }
                s.dot(x(now),altitude(now),6.,c.card);
                s.dot(x(now),altitude(now),4.4,if altitude(now)<horizon{sun}else{dusk});
            }
            Block::Ultraviolet=>{
                let Some(t)=clock_minute(at)else{return};
                let now=if clock_minute(v.at.get(11..16).unwrap_or("")).is_some_and(|last|last-t>720){t+1440}else{t};
                let x=|m:i32|20.+w*0.5+(m-now)as f32*w/1440.;
                s.label(at,20.,y+8.,w,23.,c.ink,13.,Center,true);
                let peak=v.uv_curve.iter().filter(|(m,_)|(*m-now).abs()<=720).map(|p|p.1).fold(0.,f32::max);
                let uv_y=|value:f32|y+86.-46.*value/peak.max(3.);
                let title=if v.uv_now>=0.{format!("{}  {:.0}",p.t("Indice UV","UV index"),v.uv_now)}else{"UV".into()};
                s.label(&title,20.,y+8.,w,23.,uv_color(c,v.uv_now,c.ink),14.,Left,true);
                s.label(&format!("Max  {peak:.0}"),20.,y+8.,w,23.,uv_color(c,peak as f64,c.muted),12.,Right,true);
                s.fill(x(now)-0.5,y+36.,1.,52.,c.track,0.);
                s.clip(20.,y+30.,w,66.);
                let mut here=None;
                for pair in v.uv_curve.windows(2){
                    let ((m,u),(n,v))=(pair[0],pair[1]);
                    if n<now-720||m>now+720||n-m!=60{continue;}
                    let ink=uv_color(c,((u+v)/2.)as f64,c.muted);
                    let mut line=vec![(x(m),uv_y(u))];
                    if m<=now&&now<n{
                        let cy=uv_y(u+(v-u)*(now-m)as f32/60.);
                        if m<now{line.push((x(now),cy));}
                        here=Some(cy);
                    }
                    line.push((x(n),uv_y(v)));s.trace(&line,y+86.,ink,0.14,2.,None);
                }
                if let Some(cy)=here{s.dot(x(now),cy,5.,c.card);s.dot(x(now),cy,3.5,c.ink);}
                s.unclip();
            }
            _=>{}
        }
    }
}
fn clock_minute(value:&str)->Option<i32>{
    let(h,m)=value.split_once(':')?;
    let (h,m)=(h.parse::<i32>().ok()?,m.parse::<i32>().ok()?);
    ((0..24).contains(&h)&&(0..60).contains(&m)).then_some(h*60+m)
}
fn solar_clock(n:i32)->String{let t=n.rem_euclid(1440);format!("{:02}:{:02}",t/60,t%60)}
// NOAA solar declination and hour angles. Civil twilight is at -6 degrees.
// Anchor the interval to the provider's local sunrise and sunset.
fn civil_margin(latitude:f64,date:&str,delta:i32)->Option<i32>{
    let year=date.get(..4)?.parse::<i32>().ok()?;
    let month=date.get(5..7)?.parse::<i32>().ok()?;
    if !(1..=12).contains(&month){return None;}
    let n=date.get(8..10)?.parse::<i32>().ok()?+delta+(1..month).map(|m|days_in_month(year,m)).sum::<i32>();
    let g=std::f64::consts::TAU*(n-1)as f64/(337+days_in_month(year,2))as f64;
    let d=0.006918-0.399912*g.cos()+0.070257*g.sin()-0.006758*(2.*g).cos()
        +0.000907*(2.*g).sin()-0.002697*(3.*g).cos()+0.00148*(3.*g).sin();
    let lat=latitude.to_radians();
    let angle=|h:f64|((h.to_radians().sin()-lat.sin()*d.sin())/(lat.cos()*d.cos())).acos().to_degrees();
    let m=(angle(-6.)-angle(-0.833))*4.;
    (m.is_finite()&&m>0.).then(||m.round()as i32)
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
    #[test]fn solar_window_crosses_midnight(){
        assert_eq!(solar_clock(-5),"23:55");assert_eq!(solar_clock(1444),"00:04");
        assert_eq!(clock_minute("24:00"),None);
        assert!((29..=41).contains(&civil_margin(46.,"2027-01-01",0).unwrap()));
        assert!(civil_margin(89.,"2027-06-21",0).is_none());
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
