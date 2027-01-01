// Tars - Requêtes facultatives, sans identifiant ni fichier cache - 01/01/2027 - Nicolas Richard
use crate::{model::*,wide};
use std::{ffi::c_void,net::IpAddr,ptr::{null,null_mut},time::{SystemTime,UNIX_EPOCH}};
use windows_sys::Win32::Networking::WinHttp::*;
type Handle=*mut c_void;
struct Http(Handle);
impl Drop for Http{fn drop(&mut self){unsafe{if !self.0.is_null(){WinHttpCloseHandle(self.0);}}}}
fn https(host:&str,path:&str)->Option<String>{unsafe{
    let session=Http(WinHttpOpen(wide("Tars").as_ptr(),WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,null(),null(),0));
    if session.0.is_null(){return None;}
    WinHttpSetTimeouts(session.0,3000,3500,3500,4500);
    let server=Http(WinHttpConnect(session.0,wide(host).as_ptr(),443,0));if server.0.is_null(){return None;}
    let req=Http(WinHttpOpenRequest(server.0,wide("GET").as_ptr(),wide(path).as_ptr(),null(),null(),null(),WINHTTP_FLAG_SECURE|WINHTTP_FLAG_REFRESH));
    if req.0.is_null(){return None;}
    let block=WINHTTP_DISABLE_REDIRECTS|WINHTTP_DISABLE_COOKIES|WINHTTP_DISABLE_AUTHENTICATION;
    if WinHttpSetOption(req.0,WINHTTP_OPTION_DISABLE_FEATURE,(&block as *const u32).cast(),4)==0||
        WinHttpSendRequest(req.0,null(),0,null(),0,0,0)==0||WinHttpReceiveResponse(req.0,null_mut())==0{return None}
    let mut status=0u32;let mut size=4;
    if WinHttpQueryHeaders(req.0,WINHTTP_QUERY_STATUS_CODE|WINHTTP_QUERY_FLAG_NUMBER,null(),(&mut status as *mut u32).cast(),&mut size,null_mut())==0||status!=200{return None}
    let mut body=Vec::new();let mut buf=[0u8;4096];let mut len=0u32;
    while body.len()<131072{
        if WinHttpReadData(req.0,buf.as_mut_ptr().cast(),buf.len()as u32,&mut len)==0{return None;}
        if len==0{return String::from_utf8(body).ok()}
        body.extend_from_slice(&buf[..len as usize]);
    }
    None
}}
#[derive(Default,Clone)]
pub struct Weather {
    pub city:String,pub temp:f64,pub feels:f64,pub wind:f64,
    pub gust:f64,pub uv_now:f64,pub sunrise:String,pub sunset:String,
    pub solar:Vec<(i32,i32,i32)>,pub uv_curve:Vec<(i32,f32)>,pub latitude:Option<f64>,
    pub offset:Option<i32>,pub day_flags:Vec<Option<bool>>,pub next_snow:String,
    pub at:String,pub code:i32,pub daily_codes:Vec<i32>,pub hourly_codes:Vec<i32>,
    pub rain_hours:usize,pub next_rain:String,pub days:Vec<(String,f64,f64,f64)>,pub hours:Vec<(String,f64,f64)>
}
#[derive(Default,Clone)]
struct Place { city:String, lat:String, lon:String, expires:u64 }

#[derive(Default,Clone)]
pub struct Online {
    place:Option<Place>,pub no_position:bool,pub blocked:bool,
    pub address:String,pub weather:Option<Weather>,pub busy:bool,
    pub next_ip:u64,pub next_weather:u64,pub net:u32,pub failed_ip:bool,pub failed_weather:bool,
}
pub fn location_disabled()->bool{
    use windows_sys::Win32::System::Registry::*;
    let mut start=0u32;let mut size=4;
    let service=unsafe{RegGetValueW(HKEY_LOCAL_MACHINE,wide(r"SYSTEM\CurrentControlSet\Services\lfsvc").as_ptr(),wide("Start").as_ptr(),RRF_RT_REG_DWORD,null_mut(),(&mut start as *mut u32).cast(),&mut size)};
    if service==0&&start==4{return true;}
    for hive in [HKEY_CURRENT_USER,HKEY_LOCAL_MACHINE]{
        let mut value=[0u16;16];let mut len=32;
        let err=unsafe{RegGetValueW(hive,wide(r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\location").as_ptr(),wide("Value").as_ptr(),RRF_RT_REG_SZ,null_mut(),value.as_mut_ptr().cast(),&mut len)};
        if err==0&&String::from_utf16_lossy(&value).trim_end_matches('\0').eq_ignore_ascii_case("deny"){return true;}
    }
    false
}
pub fn automatic(p:&Prefs)->bool{p.on(Location)&&!p.on(Manual)&&p.city().is_none()}
impl Online{
    pub fn position(&self,p:&Prefs)->Option<[i32;2]>{
        let v=self.place.as_ref()?;
        if !automatic(p)||!v.city.is_empty(){return None;}
        Some([(number(&v.lat)?*10.).round()as i32,(number(&v.lon)?*10.).round()as i32])
    }
    pub fn clear_ip(&mut self){self.address.clear();self.net=0;self.next_ip=0;self.failed_ip=false;}
    pub fn expire(&mut self,ms:u64){
        if self.place.as_ref().is_some_and(|place|ms>=place.expires){
            self.place=None;self.weather=None;self.next_weather=0;self.failed_weather=false;
        }
    }
    pub fn network_changed(&mut self){
        self.clear_ip();self.no_position=false;self.blocked=false;self.place=None;self.weather=None;self.next_weather=0;self.failed_weather=false;
    }
    // Refresh only an existing forecast. Never locate a device in the background.
    pub fn renew(&self,p:&Prefs,ms:u64)->bool{
        !self.busy&&p.has(WEATHER)&&p.on(Location)&&self.weather.is_some()
            &&ms>=self.next_weather&&self.place.as_ref().is_some_and(|v|ms<v.expires)
    }
    pub fn needs(&self,p:&Prefs,f:&Frame,menu:usize)->(bool,bool){
        let net=menu==NET&&p.on(Wan)&&!p.on(Privacy)&&f.index>0&&f.ms>=self.next_ip;
        let wx=p.on(Location)&&matches!(menu,WEATHER|ASTRO)&&f.ms>=self.next_weather;
        if self.busy{(false,false)}else{(net,wx)}
    }
}
pub fn public_ip()->Option<String>{
    let s=https("api.ipify.org","/")?;s.trim().parse::<IpAddr>().ok().map(|ip|ip.to_string())
}
pub type Consent=Box<dyn FnOnce()->bool+Send>;
pub fn consent(data:&Online,p:&Prefs,ms:u64)->Option<Consent>{
    if !automatic(p)||data.place.as_ref().is_some_and(|v|ms<v.expires)||location_disabled(){return None}
    use windows::Devices::Geolocation::*;
    let request=Geolocator::RequestAccessAsync().ok()?;
    Some(Box::new(move||request.join().is_ok_and(|s|s==GeolocationAccessStatus::Allowed)))
}
pub fn refresh(mut data:Online,ip:bool,wx:bool,ms:u64,index:u32,p:Prefs,permission:Option<Consent>)->Online{
    if ip{
        data.address=public_ip().unwrap_or_default();data.net=index;
        data.failed_ip=data.address.is_empty();data.next_ip=ms+if data.failed_ip{120000}else{900000};
    }
    if wx{
        if data.place.as_ref().is_none_or(|place|ms>=place.expires){data.blocked=false;data.place=if let Some(city)=p.city(){lookup(ms,city,p.on(Language))}
            else if p.on(Manual){place(ms,String::new(),p[Latitude]as f64/10.,p[Longitude]as f64/10.)}
            else if permission.is_some_and(|allow|allow()){windows_place(ms)}else{data.blocked=true;None};}
        data.no_position=automatic(&p)&&data.place.is_none();
        let now=data.place.as_ref().and_then(forecast);
        data.failed_weather=now.is_none();
        data.weather=now;
        data.next_weather=ms+if data.failed_weather{300000}else{1800000};
    }
    data.busy=false;data
}
pub fn phase()->f64{
    let time=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64();
    ((time-947182440.)/(29.530588853*86400.)).rem_euclid(1.)
}
pub fn moon()->f64{
    let phase=phase();
    50.*(1.-(std::f64::consts::TAU*phase).cos())
}
pub fn degrees(p:&Prefs,v:f64)->String{
    if !v.is_finite()||v< -150.{"—".into()}else{format!("{}{}°",if v<= -0.5{"−"}else{""},p.num(v.abs(),0))}
}

fn member<'a>(s:&'a str,key:&str)->Option<&'a str>{
    let (_,after)=s.split_once(&format!("\"{key}\""))?;
    let value=after.trim_start().strip_prefix(':')?.trim_start();
    match value.as_bytes().first()?{
        b'"'=>value[1..].split_once('"').map(|v|v.0),
        b'['=>value[1..].split_once(']').map(|v|v.0),
        b'{'=>value[1..].split_once('}').map(|v|v.0),
        _=>value.split([',','}',']']).next().map(str::trim)
    }
}
fn number(s:&str)->Option<f64>{s.parse::<f64>().ok().filter(|n|n.is_finite()&&n.abs()<1e6)}
fn array<'a>(s:&'a str,key:&str)->Vec<&'a str>{
    member(s,key).unwrap_or("").split(',').take(192).map(|v|v.trim().trim_matches('"')).collect()
}
fn place(ms:u64,city:String,lat:f64,lon:f64)->Option<Place>{
    if !(-90.0..=90.0).contains(&lat)||!(-180.0..=180.0).contains(&lon){return None;}
    Some(Place{city,lat:format!("{lat:.1}"),lon:format!("{lon:.1}"),expires:ms+43200000})
}
// The permission request starts on the foreground thread. Wait off the UI thread.
pub fn locate_for_weather(p:&Prefs)->Option<std::sync::mpsc::Receiver<Option<[i32;2]>>>{
    let permission=consent(&Online::default(),p,0)?;
    let (tx,rx)=std::sync::mpsc::channel();
    let prefs=*p;
    std::thread::Builder::new().name("Tars location".into()).spawn(move||{
        use windows_sys::Win32::System::Com::*;
        let initialized=unsafe{CoInitializeEx(null_mut(),COINIT_MULTITHREADED as u32)}>=0;
        let result=if initialized&&permission(){
            Online{place:windows_place(0),..Default::default()}.position(&prefs)
        }else{None};
        if initialized{unsafe{CoUninitialize();}}
        let _=tx.send(result);
    }).ok()?;
    Some(rx)
}
fn windows_place(ms:u64)->Option<Place>{
    use windows::{Devices::Geolocation::Geolocator,Foundation::TimeSpan};
    let geo=Geolocator::new().ok()?;
    let pos=geo.GetGeopositionAsyncWithAgeAndTimeout(TimeSpan{Duration:3000000000},TimeSpan{Duration:180000000}).ok()?.join().ok()?.Coordinate().ok()?;
    place(ms,String::new(),pos.Latitude().ok()?,pos.Longitude().ok()?)
}
fn lookup(ms:u64,name:&str,en:bool)->Option<Place>{
    use windows::{Data::Json::JsonObject,core::HSTRING};
    let encoded:String=name.bytes().map(|b|format!("%{b:02X}")).collect();
    let lang=if en{"en"}else{"fr"};
    let raw=https("geocoding-api.open-meteo.com",&format!("/v1/search?name={encoded}&count=1&language={lang}&format=json"))?;
    let item=JsonObject::Parse(&HSTRING::from(raw)).ok()?.GetNamedArray(&HSTRING::from("results")).ok()?.GetObjectAt(0).ok()?;
    let label=|key:&str|item.GetNamedString(&HSTRING::from(key)).ok().map(|v|v.to_string_lossy());
    let name=format!("{}  {}",label("name")?,label("country_code").unwrap_or_default());
    place(ms,name,item.GetNamedNumber(&HSTRING::from("latitude")).ok()?,item.GetNamedNumber(&HSTRING::from("longitude")).ok()?)
}
fn forecast(place:&Place)->Option<Weather>{
    let (lat,lon)=(&place.lat,&place.lon);
    let path=format!("/v1/forecast?latitude={lat}&longitude={lon}&timezone=auto&current=temperature_2m,apparent_temperature,wind_speed_10m,wind_gusts_10m,uv_index,weather_code&daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,sunrise,sunset&past_days=1&hourly=uv_index,temperature_2m,cloud_cover,weather_code,is_day,rain,showers,snowfall,precipitation_probability&forecast_days=7");
    let weather=https("api.open-meteo.com",&path)?;
    let mut data=parse(&weather,place.city.clone())?;
    data.latitude=lat.parse().ok();
    data.offset=member(&weather,"utc_offset_seconds").and_then(|v|v.parse::<i32>().ok()).filter(|s|s.unsigned_abs()<=50400);
    Some(data)
}
pub fn day_short<'a>(p:&Prefs,date:&str)->&'a str{
    let Some((y,m,d))=date.get(..10).and_then(|dt|{
        let mut v=dt.split('-');
        Some((v.next()?.parse::<i32>().ok()?,v.next()?.parse::<i32>().ok()?,v.next()?.parse::<i32>().ok()?))
    })else{return "—"};
    if !(1..=9999).contains(&y)||!(1..=12).contains(&m)||!(1..=31).contains(&d){return "—";}
    let y=y-i32::from(m<3);
    let i=(y+y/4-y/100+y/400+[0,3,2,5,0,3,5,1,4,6,2,4][(m-1)as usize]+d+6).rem_euclid(7)as usize;
    p.t(["lun.","mar.","mer.","jeu.","ven.","sam.","dim."][i],["Mon","Tue","Wed","Thu","Fri","Sat","Sun"][i])
}
impl Weather{
    pub fn clock(&self)->String{
        if let Some(offset)=self.offset{
            let now=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()as i64;
            let minute=(now+offset as i64).rem_euclid(86400)/60;
            return format!("{:02}:{:02}",minute/60,minute%60);
        }
        self.at.get(11..16).unwrap_or("").to_string()
    }
    pub fn is_night(&self,clock:&str)->bool{
        clock<self.sunrise.as_str()||clock>=self.sunset.as_str()
    }
    pub fn snow_next(&self)->bool{!self.next_snow.is_empty()&&(self.next_rain.is_empty()||self.next_snow<=self.next_rain)}
    pub fn event(&self,p:&Prefs,compact:bool)->Option<String>{
        let snow=self.snow_next();
        let next=if snow{&self.next_snow}else{&self.next_rain};
        let kind=if snow{p.t("Neige","Snow")}else{p.t("Pluie","Rain")};
        let day=next.get(..10)?;
        let h=next.get(11..13)?.parse::<u8>().ok()?;
        let minute=next.get(14..16)?.parse::<u8>().ok()?;
        if minute>=60||h>23{return None;}
        let hour=if p.on(Language){format!("{h}:00")}else if compact{format!("{h} h")}else{format!("{h} {}",if h<2{"heure"}else{"heures"})};
        if Some(day)==self.at.get(..10){return Some(format!("{kind} {hour}"));}
        let short=day_short(p,next);
        let mut day=short.trim_end_matches('.');
        if !compact{
            day=match short{
                "lun."=>"lundi","mar."=>"mardi","mer."=>"mercredi","jeu."=>"jeudi","ven."=>"vendredi","sam."=>"samedi","dim."=>"dimanche",
                "Mon"=>"Monday","Tue"=>"Tuesday","Wed"=>"Wednesday","Thu"=>"Thursday","Fri"=>"Friday","Sat"=>"Saturday","Sun"=>"Sunday",_=>day
            };
        }
        Some(format!("{kind} {day} {hour}"))
    }
    pub fn rain_label(&self,p:&Prefs)->Option<String>{self.event(p,false)}
}
fn parse(s:&str,city:String)->Option<Weather>{
    let cur=member(s,"current")?;let d=member(s,"daily")?;let h=member(s,"hourly")?;
    let value=|k:&str|number(member(cur,k)?);
    let at=member(cur,"time")?;
    if at.len()!=16||!at.is_ascii(){return None;}
    let dates=array(d,"time");
    let today=dates.iter().position(|v|*v==&at[..10]).unwrap_or(0);
    let time=|k:&str|array(d,k).get(today).and_then(|s|s.get(11..16)).unwrap_or("—").to_string();
    let mut v=Weather{city,at:at.into(),code:value("weather_code").unwrap_or(-1.)as i32,
        temp:value("temperature_2m")?,feels:value("apparent_temperature")?,
        wind:value("wind_speed_10m")?,gust:value("wind_gusts_10m").unwrap_or(-1.),uv_now:value("uv_index").unwrap_or(-1.),
        sunrise:time("sunrise"),sunset:time("sunset"),..Default::default()};
    let lows=array(d,"temperature_2m_min");let highs=array(d,"temperature_2m_max");let probabilities=array(d,"precipitation_probability_max");
    let daily=array(d,"weather_code");
    let rises=array(d,"sunrise");let sets=array(d,"sunset");
    let minute=|iso:&str|->Option<i32>{
        let h=iso.get(11..13)?.parse::<i32>().ok()?;let m=iso.get(14..16)?.parse::<i32>().ok()?;
        ((0..24).contains(&h)&&(0..60).contains(&m)).then_some(h*60+m)
    };
    for (i,date) in dates.iter().enumerate(){
        if let Some((a,b))=rises.get(i).and_then(|t|minute(t)).zip(sets.get(i).and_then(|t|minute(t))){
            if b>a&&date.len()==10{v.solar.push((i as i32-today as i32,a,b));}
        }
    }
    for(i,day)in dates.iter().enumerate().skip(today).take(7){
        if day.len()!=10||!day.is_ascii(){continue;}
        v.daily_codes.push(daily.get(i).and_then(|x|x.parse().ok()).unwrap_or(-1));
        v.days.push((day.to_string(),number(lows.get(i)?)?,number(highs.get(i)?)?,number(probabilities.get(i)?).unwrap_or(-1.)));
    }
    let temperatures=array(h,"temperature_2m");let clouds=array(h,"cloud_cover");
    let daylight=array(h,"is_day");let snow=array(h,"snowfall");let codes=array(h,"weather_code");let rain=array(h,"rain");let showers=array(h,"showers");let chance=array(h,"precipitation_probability");
    let uv=array(h,"uv_index");
    for(i,hour)in array(h,"time").iter().enumerate(){
        if let Some(index)=dates.iter().position(|day|Some(*day)==hour.get(..10)){
            let delta=index as i32-today as i32;
            if delta.abs()<=1{
                if let Some((m,u))=minute(hour).zip(uv.get(i).and_then(|x|number(x)).filter(|u|*u>=0.)){
                    v.uv_curve.push((delta*1440+m,u as f32));
                }
            }
        }
        if *hour<=at||hour.len()!=16||!hour.is_ascii(){continue}
        let amount=|items:&[&str]|items.get(i).and_then(|s|number(s)).unwrap_or(0.);
        if chance.get(i).and_then(|s|number(s)).is_some()&&rain.get(i).and_then(|s|number(s)).is_some()&&showers.get(i).and_then(|s|number(s)).is_some(){v.rain_hours+=1;}
        if v.next_rain.is_empty()&&amount(&chance)>=50.&&amount(&rain)+amount(&showers)>0.{v.next_rain=hour.to_string();}
        let code=codes.get(i).and_then(|x|x.parse::<i32>().ok()).unwrap_or(-1);
        if v.next_snow.is_empty()&&amount(&chance)>=50.&&(amount(&snow)>0.||matches!(code,71..=77|85|86)){v.next_snow=hour.to_string();}
        if v.hours.len()>=24{continue;}
        v.day_flags.push(daylight.get(i).and_then(|x|match *x{"1"=>Some(true),"0"=>Some(false),_=>None}));
        v.hourly_codes.push(codes.get(i).and_then(|x|x.parse().ok()).unwrap_or(-1));
        v.hours.push((hour[11..].to_string(),number(temperatures.get(i)?)?,number(clouds.get(i)?)?));

    }
    Some(v)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn opt_in_only(){
        let mut v=Frame::default();v.ms=1;v.index=1;let p=Prefs::default();let a=Online::default();
        for m in 0..=COUNT{let (network,weather)=a.needs(&p,&v,m);
            assert_eq!(weather,m==WEATHER||m==ASTRO);assert_eq!(network,m==NET);}
    }
    #[test]fn midnight_and_solar_boundaries(){
        let w=Weather{sunrise:"08:21".into(),sunset:"17:06".into(),..Weather::default()};
        assert!(w.is_night("00:00")&&w.is_night("08:20")&&w.is_night("17:06"));
        assert!(!w.is_night("08:21")&&!w.is_night("17:05"));
    }
    #[test]fn no_location_polling(){
        let mut a=Online{next_weather:1800000,place:Some(Place::default()),..Default::default()};
        let mut f=Frame::default();f.ms=1799999;
        let p=Prefs::default();assert_eq!(a.needs(&p,&f,ASTRO),(false,false));
        f.ms+=1;assert!(!a.needs(&p,&f,COUNT).1);assert!(a.needs(&p,&f,WEATHER).1);
        a.weather=Some(Weather::default());a.expire(f.ms);assert!(a.place.is_none()&&a.weather.is_none());
        let mut p=p;p[Location]=0;assert_eq!(a.needs(&p,&f,WEATHER),(false,false));
        a.network_changed();assert!(a.place.is_none());
    }
    #[test]fn rain_is_local_and_excludes_snow_and_unlikely_showers(){
        let raw=r#"{"current":{"time":"2027-01-01T22:15","temperature_2m":1,"apparent_temperature":1,"precipitation":0,"cloud_cover":30,"wind_speed_10m":0,"relative_humidity_2m":67},"daily":{"time":[]},"hourly":{"time":["2027-01-01T22:00","2027-01-01T23:00","2027-01-02T00:00","2027-01-02T01:00"],"temperature_2m":[1,1,1,1],"cloud_cover":[30,50,80,100],"rain":[1,1,0,0],"showers":[0,null,0,1],"precipitation_probability":[80,10,90,65]}}"#;
        let mut v=parse(raw,"".into()).unwrap();
        let p=Prefs::default();
        assert_eq!(v.rain_label(&p).as_deref(),Some("Pluie samedi 1 heure"));
        v.next_rain="2027-01-01T23:00".into();assert_eq!(v.rain_label(&p).as_deref(),Some("Pluie 23 heures"));
        v.next_rain="2027-01-01T07:05".into();assert_eq!(v.event(&p,true).as_deref(),Some("Pluie 7 h"));
        v.next_rain="2027-01-01T07:60".into();assert!(v.event(&p,true).is_none());
        v.next_rain="2027-01-02T05:00".into();assert_eq!(v.rain_label(&p).as_deref(),Some("Pluie samedi 5 heures"));
        v.next_snow="2027-01-02T03:00".into();assert_eq!(v.event(&p,true).as_deref(),Some("Neige sam 3 h"));
        assert_eq!(day_short(&p,"2027-00-01"),"—");
    }
    #[test]fn renewal_never_triggers_a_location_lookup(){
        let mut p=Prefs::default();p[Visible]|=1<<WEATHER;
        let mut data=Online{weather:Some(Weather::default()),next_weather:200,..Default::default()};
        assert!(!data.renew(&p,200));
        data.place=Some(Place{expires:400,..Default::default()});
        assert!(!data.renew(&p,199));assert!(data.renew(&p,200));assert!(!data.renew(&p,400));
        p[Location]=0;assert!(!data.renew(&p,200));
    }
    #[test]fn location_is_coarse_and_valid(){
        let a=place(0,String::new(),42.336,-0.356).unwrap();assert_eq!((&a.lat[..],&a.lon[..]),("42.3","-0.4"));
        assert!(place(0,String::new(),91.,0.).is_none());
        let mut p=Prefs::default();p[Manual]=1;assert!(consent(&Online::default(),&p,0).is_none());
        p[Manual]=0;p.set_cities("Paris");p[CityIndex]=1;assert!(consent(&Online::default(),&p,0).is_none());
    }
    #[test]fn no_location_hint_for_favorites_or_manual(){
        let mut p=Prefs::default();
        let data=refresh(Online::default(),false,true,0,0,p,None);
        assert!(data.no_position);assert!(data.weather.is_none());
        p[Manual]=1;assert!(!automatic(&p));p[Manual]=0;p.set_cities("Paris");p[CityIndex]=1;assert!(!automatic(&p));
        p[CityIndex]=0;p[Location]=0;assert!(!automatic(&p));
    }
    #[test]fn city_daylight_boundaries(){
        let v=Weather{sunrise:"07:26".into(),sunset:"19:42".into(),..Default::default()};
        for t in ["00:00","07:25","19:42","23:59"]{assert!(v.is_night(t));}
        for t in ["07:26","12:00","19:41"]{assert!(!v.is_night(t));}
    }
    #[test]fn forecast_smoke(){
        if std::env::var_os("TARS_TEST_FORECAST").is_none(){return;}
        unsafe{windows_sys::Win32::System::Com::CoInitializeEx(std::ptr::null_mut(),0);}
        let city=lookup(0,"Paris",true).expect("city");
        let v=forecast(&city).expect("forecast");
        assert!(v.uv_curve.len()>=70&&v.solar.len()>=3&&v.days[0].0==v.at[..10]);
        assert!(v.offset.is_some()&&v.day_flags.iter().all(Option::is_some)&&v.hourly_codes.iter().all(|&x|x>=0));
        assert!(v.temp.is_finite()&&v.hours.len()>=6&&v.days.len()==7&&v.gust>=0.&&v.uv_now>=0.);
        unsafe{windows_sys::Win32::System::Com::CoUninitialize();}
    }
    #[test]fn parse_invalid(){assert!(parse("{}",String::new()).is_none());assert_eq!(number("NaN"),None);}
}
