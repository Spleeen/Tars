// Tars - Capteurs graphiques Windows sans service externe - 29/12/2026 - Nicolas Richard
use crate::{model::Frame,telemetry::string,wide};
use windows_sys::{Wdk::Graphics::Direct3D::*,Win32::System::Performance::*};
use std::{mem::size_of,ptr::{null,null_mut}};
#[derive(Default)]
pub struct Adapter{
    h:u32,key:String,bytes:f64,max_fan:u32,limit:f64,
    query:PDH_HQUERY,usage:PDH_HCOUNTER,memory:PDH_HCOUNTER,
    data:Vec<u64>,disabled:bool,nvidia:bool,missing:u8,
}
impl Drop for Adapter{
    fn drop(&mut self){unsafe{
        if !self.query.is_null(){PdhCloseQuery(self.query);}
        if self.h!=0{D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER{hAdapter:self.h});}
    }}
}
unsafe fn read<T:Default>(h:u32,kind:i32)->Option<T>{
    let mut result=T::default();
    let mut query=D3DKMT_QUERYADAPTERINFO{hAdapter:h,Type:kind,pPrivateDriverData:(&mut result as *mut T).cast(),PrivateDriverDataSize:size_of::<T>()as u32};
    (D3DKMTQueryAdapterInfo(&mut query)>=0).then_some(result)
}
fn engine(name:&str,key:&str)->Option<usize>{
    let after=name.split_once("luid_").map(|(_,v)|v)?;
    let (luid,tail)=after.split_once("_eng_")?;
    if !luid.eq_ignore_ascii_case(key.strip_prefix("luid_")?){return None;}
    let id=tail.split_once('_')?.0.parse().ok()?;
    (id<128).then_some(id)
}
impl Adapter{
    unsafe fn probe(&mut self,nvidia:bool){
        self.disabled=true;
        let mut all=[D3DKMT_ADAPTERINFO::default();32];
        let mut request=D3DKMT_ENUMADAPTERS2{NumAdapters:all.len()as u32,pAdapters:all.as_mut_ptr()};
        if D3DKMTEnumAdapters2(&mut request)<0{return;}
        for dev in all.iter().take(request.NumAdapters as usize){
            let h=dev.hAdapter;if h==0{continue;}
            let kind=read::<D3DKMT_ADAPTERTYPE>(h,KMTQAITYPE_ADAPTERTYPE).map(|v|v.Anonymous.Value).unwrap_or(0);
            let video=read::<D3DKMT_SEGMENTSIZEINFO>(h,KMTQAITYPE_GETSEGMENTSIZE).map(|v|v.DedicatedVideoMemorySize).unwrap_or(0);
            let vendor=read::<D3DKMT_ADAPTERREGISTRYINFO>(h,KMTQAITYPE_ADAPTERREGISTRYINFO)
                .is_some_and(|a|string(&a.AdapterString).to_ascii_lowercase().contains("nvidia"));
            if kind&1==0||kind&4!=0||nvidia&&!vendor||self.h!=0&&video as f64<=self.bytes{
                D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER{hAdapter:h});continue;
            }
            if self.h!=0{D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER{hAdapter:self.h});}
            self.nvidia=vendor;self.h=h;self.bytes=video as f64;self.disabled=false;
            self.key=format!("luid_0x{:08x}_0x{:08x}_phys_0",dev.AdapterLuid.HighPart as u32,dev.AdapterLuid.LowPart);
        }
        if self.disabled{return;}
        if let Some(caps)=read::<D3DKMT_ADAPTER_PERFDATACAPS>(self.h,KMTQAITYPE_ADAPTERPERFDATA_CAPS){
            self.max_fan=caps.MaxFanRPM;
            if (450..=1500).contains(&caps.TemperatureWarning){self.limit=caps.TemperatureWarning as f64/10.;}
        }
    }
    unsafe fn counters(&mut self,f:&mut Frame,apps:bool){
        if self.query.is_null(){
            if PdhOpenQueryW(null(),0,&mut self.query)!=0{return;}
            let path=format!(r"\GPU Adapter Memory({})\Dedicated Usage",self.key);
            PdhAddEnglishCounterW(self.query,wide(&path).as_ptr(),0,&mut self.memory);
            PdhAddEnglishCounterW(self.query,wide(r"\GPU Engine(*)\Utilization Percentage").as_ptr(),0,&mut self.usage);
        }
        if PdhCollectQueryData(self.query)!=0{return;}
        if !self.memory.is_null()&&self.bytes>0.{
            let mut item=PDH_FMT_COUNTERVALUE::default();
            if PdhGetFormattedCounterValue(self.memory,PDH_FMT_DOUBLE,null_mut(),&mut item)==0&&item.CStatus<=1&&item.Anonymous.doubleValue>=0.{
                f.raw.vram=self.bytes;f.raw.used=item.Anonymous.doubleValue;
            }
        }
        if self.usage.is_null(){return;}
        let mut n=0;let mut bytes=(self.data.len()*8)as u32;
        let mut ptr=if bytes==0{null_mut()}else{self.data.as_mut_ptr().cast()};
        for _ in 0..3{
            let status=PdhGetFormattedCounterArrayW(self.usage,PDH_FMT_DOUBLE,&mut bytes,&mut n,ptr);
            if status==PDH_MORE_DATA&&bytes>0&&bytes<16*1024*1024{
                self.data.resize(bytes as usize/8+512,0);ptr=self.data.as_mut_ptr().cast();bytes=(self.data.len()*8)as u32;
                continue;
            }
            if status!=0||ptr.is_null()||n as usize*size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>()>self.data.len()*8{return;}
            let mut engines=[0f64;128];let mut matched=false;
            let end=self.data.as_ptr_range().end as usize;
            for x in std::slice::from_raw_parts(ptr,n as usize){
                let addr=x.szName as usize;
                if x.FmtValue.CStatus>1||addr<self.data.as_ptr()as usize||addr>=end||addr%2!=0{continue;}
                let units=std::slice::from_raw_parts(x.szName,((end-addr)/2).min(256));
                let mut buf=[0u8;256];let len=units.iter().position(|&x|x==0).unwrap_or(units.len());
                for(i,&u)in units[..len].iter().enumerate(){buf[i]=u as u8;}
                let Ok(name)=std::str::from_utf8(&buf[..len])else{continue;};
                if let Some(i)=engine(&name,&self.key){
                    let v=x.FmtValue.Anonymous.doubleValue;
                    if v>=0.&&v.is_finite(){engines[i]+=v;matched=true;
                        if apps&&v>0.{if let Some(pid)=name.strip_prefix("pid_").and_then(|s|s.split_once('_')).and_then(|x|x.0.parse::<u32>().ok()){
                            let load=f.gpu_pids.entry(pid).or_default();*load=load.max(v);
                        }}}
                }
            }
            if matched{f.raw.gpu=engines.into_iter().fold(0.,f64::max).clamp(0.,100.);}
            break;
        }
    }
    pub fn wants_driver(&mut self,f:&Frame,mask:u32,open_power:bool)->bool{
        if f.gpu<0.{self.missing=self.missing.saturating_add(1);}else{self.missing=0;}
        self.disabled||self.nvidia&&(open_power||f.temp<0.||self.missing>=3||mask&8!=0&&f.rpm<0.||mask&4!=0&&f.fan<0.)
    }
    pub fn supplement(&mut self,f:&mut Frame,mask:u32){unsafe{
        if self.disabled{return;}
        let driver=f.vram>0.||f.gpu>=0.;
        let rpm=mask&8!=0&&f.rpm<0.;let fan=mask&4!=0&&f.fan<0.;
        let clock=mask&2!=0&&f.clock<0.;
        let apps=mask&256!=0;if driver&&!apps&&!rpm&&!fan&&!clock&&f.temp>0.{return;}
        if self.h==0{self.probe(driver);}
        if self.h==0{return;}
        if !driver||apps{let original=(f.raw.gpu,f.raw.vram,f.raw.used);self.counters(f,apps);
            if driver{(f.raw.gpu,f.raw.vram,f.raw.used)=original;}
        }
        if f.limit<=0.&&self.limit>0.{f.raw.limit=self.limit;}
        if let Some(data)=read::<D3DKMT_ADAPTER_PERFDATA>(self.h,KMTQAITYPE_ADAPTERPERFDATA){
            if f.temp<0.&&(10..=1500).contains(&data.Temperature){f.raw.temp=data.Temperature as f64/10.;}
            if data.FanRPM<=25000&&(data.FanRPM>0||self.max_fan>0){
                if rpm{f.raw.rpm=data.FanRPM as f64;}
                if fan&&self.max_fan>0{f.raw.fan=100.*data.FanRPM as f64/self.max_fan as f64;}
            }
        }
        if clock{
            if let Some(data)=read::<D3DKMT_NODE_PERFDATA>(self.h,KMTQAITYPE_NODEPERFDATA){
                if data.Frequency>0{f.raw.clock=data.Frequency as f64/1e6;}
            }
        }
    }}
}
#[cfg(test)]
mod tests{
    #[test]fn groups_by_luid(){
        assert_eq!(super::engine("pid_432_luid_abc_phys_0_eng_8_engtype_3D","luid_abc_phys_0"),Some(8));
        assert_eq!(super::engine("pid_432_luid_ABC_phys_0_eng_8_engtype_3D","luid_abc_phys_0"),Some(8));
        assert_eq!(super::engine("pid_432_luid_abc_phys_1_eng_8_engtype_3D","luid_abc_phys_0"),None);
    }
}
