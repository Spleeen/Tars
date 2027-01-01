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
    pub uv:f64,pub sunrise:String,pub sunset:String,
    pub at:String,pub code:i32,pub daily_codes:Vec<i32>,pub hourly_codes:Vec<i32>,
    pub rain_hours:usize,pub next_rain:String,pub tomorrow_sunrise:String,pub days:Vec<(String,f64,f64,f64)>,pub hours:Vec<(String,f64,f64)>
}
#[derive(Default,Clone)]
struct Place { city:String, lat:String, lon:String, expires:u64 }

#[derive(Default,Clone)]
pub struct Online {
    place:Option<Place>,
    pub address:String,pub weather:Option<Weather>,pub busy:bool,
    pub next_ip:u64,pub next_weather:u64,pub net:u32,pub failed_ip:bool,pub failed_weather:bool,
}
impl Online{
    pub fn clear_ip(&mut self){self.address.clear();self.net=0;self.next_ip=0;self.failed_ip=false;}
    pub fn expire(&mut self,ms:u64){
        if self.place.as_ref().is_some_and(|place|ms>=place.expires){
            self.place=None;self.weather=None;self.next_weather=0;self.failed_weather=false;
        }
    }
    pub fn network_changed(&mut self){
        self.clear_ip();self.place=None;self.weather=None;self.next_weather=0;self.failed_weather=false;
    }
    // A visible rain indicator may renew an existing forecast, never the IP lookup.
    pub fn renew(&self,p:&Prefs,ms:u64)->bool{
        !self.busy&&p.has(WEATHER)&&p.on(Location)&&p.on(RainNotice)&&self.weather.is_some()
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
pub fn refresh(mut data:Online,ip:bool,wx:bool,ms:u64,index:u32,p:Prefs)->Online{
    if ip{
        data.address=public_ip().unwrap_or_default();data.net=index;
        data.failed_ip=data.address.is_empty();data.next_ip=ms+if data.failed_ip{120000}else{900000};
    }
    if wx{
        if data.place.as_ref().is_none_or(|place|ms>=place.expires){data.place=if p.on(Manual){Some(Place{city:String::new(),lat:format!("{:.1}",p[Latitude]as f64/10.),lon:format!("{:.1}",p[Longitude]as f64/10.),expires:ms+43200000})}else{coarse_place(ms)};}
        let now=data.place.as_ref().and_then(forecast);
        data.failed_weather=now.is_none();
        if now.is_some(){data.weather=now;}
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
fn coarse_place(ms:u64)->Option<Place>{
    // Only invoked on explicit Weather/Astronomy menu activation. No persisted location.
    let geo=https("ipwho.is","/?fields=success,city,latitude,longitude")?;
    if member(&geo,"success")?!="true"{return None}
    let lat=number(member(&geo,"latitude")?)?;let lon=number(member(&geo,"longitude")?)?;
    if lat.abs()>90.||lon.abs()>180.{return None;}
    let city=member(&geo,"city").unwrap_or("").chars().filter(|c|!c.is_control()).take(72).collect::<String>();
    Some(Place{city,lat:format!("{lat:.1}"),lon:format!("{lon:.1}"),expires:ms+43200000})
}
fn forecast(place:&Place)->Option<Weather>{
    let (lat,lon)=(&place.lat,&place.lon);
    let path=format!("/v1/forecast?latitude={lat}&longitude={lon}&timezone=auto&current=temperature_2m,apparent_temperature,wind_speed_10m,weather_code&daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,sunrise,sunset,uv_index_max&hourly=temperature_2m,cloud_cover,weather_code,rain,showers,precipitation_probability&forecast_days=7");
    let weather=https("api.open-meteo.com",&path)?;
    parse(&weather,place.city.clone())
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
    pub fn rain_time(&self,p:&Prefs)->Option<String>{
        let next=&self.next_rain;
        let day=next.get(..10)?;
        let hour=format!("{}{}",next.get(11..13)?,p.t(" h",":00"));
        if Some(day)==self.at.get(..10){Some(hour)}
        else{Some(format!("{} {hour}",day_short(p,next)))}
    }
    pub fn rain_label(&self,p:&Prefs)->Option<String>{
        Some(format!("{} {}",p.t("Pluie","Rain"),self.rain_time(p)?))
    }
}
fn parse(s:&str,city:String)->Option<Weather>{
    let cur=member(s,"current")?;let d=member(s,"daily")?;let h=member(s,"hourly")?;
    let value=|k:&str|number(member(cur,k)?);
    let at=member(cur,"time")?;
    if at.len()!=16||!at.is_ascii(){return None;}
    let time=|k:&str|array(d,k).first().and_then(|s|s.get(11..16)).unwrap_or("—").to_string();
    let mut v=Weather{city,at:at.into(),code:value("weather_code").unwrap_or(-1.)as i32,
        tomorrow_sunrise:array(d,"sunrise").get(1).and_then(|t|t.get(11..16)).unwrap_or("—").into(),temp:value("temperature_2m")?,feels:value("apparent_temperature")?,
        wind:value("wind_speed_10m")?,
        uv:number(array(d,"uv_index_max").first()?).unwrap_or(-1.),
        sunrise:time("sunrise"),sunset:time("sunset"),..Default::default()};
    let lows=array(d,"temperature_2m_min");let highs=array(d,"temperature_2m_max");let probabilities=array(d,"precipitation_probability_max");
    let daily=array(d,"weather_code");
    for(i,day)in array(d,"time").iter().take(7).enumerate(){
        if day.len()!=10||!day.is_ascii(){continue;}
        v.daily_codes.push(daily.get(i).and_then(|x|x.parse().ok()).unwrap_or(-1));
        v.days.push((day.to_string(),number(lows.get(i)?)?,number(highs.get(i)?)?,number(probabilities.get(i)?).unwrap_or(-1.)));
    }
    let temperatures=array(h,"temperature_2m");let clouds=array(h,"cloud_cover");
    let codes=array(h,"weather_code");let rain=array(h,"rain");let showers=array(h,"showers");let chance=array(h,"precipitation_probability");
    for(i,hour)in array(h,"time").iter().enumerate(){
        if *hour<=at||hour.len()!=16||!hour.is_ascii(){continue}
        let amount=|items:&[&str]|items.get(i).and_then(|s|number(s)).unwrap_or(0.);
        if chance.get(i).and_then(|s|number(s)).is_some()&&rain.get(i).and_then(|s|number(s)).is_some()&&showers.get(i).and_then(|s|number(s)).is_some(){v.rain_hours+=1;}
        if v.next_rain.is_empty()&&amount(&chance)>=50.&&amount(&rain)+amount(&showers)>0.{v.next_rain=hour.to_string();}
        if v.hours.len()>=24{continue;}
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
        assert_eq!(v.rain_label(&p).as_deref(),Some("Pluie sam. 01 h"));
        v.next_rain="2027-01-01T23:00".into();assert_eq!(v.rain_label(&p).as_deref(),Some("Pluie 23 h"));
        assert_eq!(day_short(&p,"2027-00-01"),"—");
    }
    #[test]fn renewal_never_triggers_a_location_lookup(){
        let mut p=Prefs::default();p[Visible]|=1<<WEATHER;
        let mut data=Online{weather:Some(Weather::default()),next_weather:200,..Default::default()};
        assert!(!data.renew(&p,200));
        data.place=Some(Place{expires:400,..Default::default()});
        assert!(!data.renew(&p,199));assert!(data.renew(&p,200));assert!(!data.renew(&p,400));
        p[RainNotice]=0;assert!(!data.renew(&p,200));
    }
    #[test]fn parse_invalid(){assert!(parse("{}",String::new()).is_none());assert_eq!(number("NaN"),None);}
}
