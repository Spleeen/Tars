// Tars - Collecte hors du fil graphique - 01/01/2027 - Nicolas Richard
use crate::{model::*,wide};
use std::{collections::HashMap,ptr::{null,null_mut},mem::size_of};
use windows_sys::Win32::{
    Foundation::*,NetworkManagement::{IpHelper::*,Ndis::IfOperStatusUp},Networking::WinSock::*,
    Storage::FileSystem::GetVolumeInformationW,System::{Threading::*,Diagnostics::ToolHelp::*,Memory::*,
    Power::*,ProcessStatus::*,Performance::*,SystemInformation::GetTickCount64,Registry::*}
};

#[path="netdata.rs"] mod netdata;
#[path="process_batch.rs"] mod batch;
pub fn tick()->u64{unsafe{GetTickCount64()}}
pub fn string(input:&[u16])->String{String::from_utf16_lossy(&input[..input.iter().position(|c|*c==0).unwrap_or(input.len())])}
unsafe fn link(choice:i32)->Option<MIB_IF_ROW2>{
    let mut row=MIB_IF_ROW2::default();
    if choice==0{
        if GetBestInterface(0x01010101,&mut row.InterfaceIndex)!=0||GetIfEntry2(&mut row)!=0||row.OperStatus!=IfOperStatusUp{return None;}
    }else{
        let mut table=null_mut();
        if GetIfTable2(&mut table)!=0{return None}
        let kind=if choice==1{6}else{71};
        let all=std::slice::from_raw_parts((*table).Table.as_ptr(),(*table).NumEntries as usize);
        for item in all{
            if item.OperStatus==IfOperStatusUp&&item.Type==kind&&(row.InterfaceIndex==0||item.ReceiveLinkSpeed>row.ReceiveLinkSpeed){row=*item;}
        }
        FreeMibTable(table.cast());
    }
    (row.InterfaceIndex!=0).then_some(row)
}
unsafe fn local_ip(index:u32)->String{
    let mut result=String::new();let mut t=null_mut();
    if GetUnicastIpAddressTable(AF_INET,&mut t)==0{
        let all=std::slice::from_raw_parts((*t).Table.as_ptr(),(*t).NumEntries as usize);
        for row in all{
            if row.InterfaceIndex==index&&row.DadState==IpDadStatePreferred{
                let mut out=[0u16;64];
                if !InetNtopW(AF_INET as i32,(&row.Address.Ipv4.sin_addr as *const IN_ADDR).cast(),out.as_mut_ptr(),out.len()).is_null(){result=string(&out);break;}
            }
        }
        FreeMibTable(t.cast());
    }
    result
}
fn decode_temp(bytes:&[u8],f:&mut Frame)->bool{
    let u=|i:usize|u32::from_le_bytes(bytes[i..i+4].try_into().unwrap());
    if bytes.len()<2686{return false}
    let count=u(1536) as usize;let processors=u(1540) as usize;
    if !(1..=256).contains(&count)||!(1..=128).contains(&processors)||count*processors>256{return false}
    for i in 0..(count*processors).min(128){
        let mut v=f32::from_bits(u(1544+4*i)) as f64;
        let mut limit=u(1024+4*(i/count)) as f64;
        if bytes[2684]!=0{
            v=(v-32.)/1.8;if limit>165.{limit=(limit-32.)/1.8;}
        }
        if bytes[2685]!=0{if !(50.0..=140.).contains(&limit){continue;}v=limit-v;}
        if !v.is_finite()||!(1.0..=135.).contains(&v){continue}
        f.temperature.push(v);f.ct=f.ct.max(v);
        if (55.0..=140.).contains(&limit){f.tj=limit;}
    }
    if bytes.len()>=3208&&bytes[2687]!=0&&u(2688)>=2{
        let power=f32::from_bits(u(3204)) as f64;
        if (0.01..1800.).contains(&power){f.watts=power;}
    }
    if f.ct>0.{f.source="Core Temp";true}else{false}
}
unsafe fn shared_temperature(f:&mut Frame)->bool{
    for (name,len) in [("CoreTempMappingObjectEx",3208usize),("CoreTempMappingObject",2686)]{
        let h=OpenFileMappingW(FILE_MAP_READ,0,wide(name).as_ptr());
        if h.is_null(){continue;}
        let view=MapViewOfFile(h,FILE_MAP_READ,0,0,len);let mut valid=false;
        if !view.Value.is_null(){
            let mut buf=[0u8;3208];
            std::ptr::copy_nonoverlapping(view.Value.cast::<u8>(),buf.as_mut_ptr(),len);
            UnmapViewOfFile(view);
            valid=decode_temp(&buf[..len],f);
        }
        CloseHandle(h);if valid{return true;}
    }
    false
}
#[derive(Default)]
struct Counters{thermal:PDH_HCOUNTER,query:PDH_HQUERY,mask:u32,disks:[[PDH_HCOUNTER;3];26],cores:Vec<PDH_HCOUNTER>,freq:PDH_HCOUNTER,perf:PDH_HCOUNTER,watts:PDH_HCOUNTER}
impl Drop for Counters{fn drop(&mut self){if !self.query.is_null(){unsafe{PdhCloseQuery(self.query);}}}}
unsafe fn add(q:PDH_HQUERY,path:&str)->PDH_HCOUNTER{
    let mut h=null_mut();PdhAddEnglishCounterW(q,wide(path).as_ptr(),0,&mut h);h
}
const PDH_FMT_NOCAP100:u32=0x8000;
unsafe fn value(h:PDH_HCOUNTER)->f64{
    let mut n=PDH_FMT_COUNTERVALUE::default();
    if h.is_null()||PdhGetFormattedCounterValue(h,PDH_FMT_DOUBLE|PDH_FMT_NOCAP100,null_mut(),&mut n)!=0||n.CStatus>1{return -1.}
    let x=n.Anonymous.doubleValue;if x.is_finite(){x}else{-1.}
}
fn sensor_cpu(name:&str,kelvin:f64)->Option<f64>{
    let leaf=name.rsplit(['.','\\']).next()?.to_ascii_uppercase();
    let value=kelvin-273.15;
    (matches!(leaf.as_str(),"CPU"|"CPU0"|"CPU1"|"CPUZ"|"TCPU"|"CPUT"|"CPU PACKAGE"|"CPU PACKAGE TEMPERATURE")
        &&(1.0..=125.).contains(&value)).then_some(value)
}
unsafe fn named_temperature(counter:PDH_HCOUNTER)->Option<f64>{
    let mut buffer=[0u64;512];let mut bytes=4096;let mut n=0;
    let items=buffer.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
    if PdhGetFormattedCounterArrayW(counter,PDH_FMT_DOUBLE|PDH_FMT_NOCAP100,&mut bytes,&mut n,items)!=0||n as usize>4096/size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>(){return None;}
    let mut best=None::<f64>;
    for item in std::slice::from_raw_parts(items,n as usize){
        if item.szName.is_null()||item.FmtValue.CStatus>1{continue;}
        let start=item.szName as usize;let base=buffer.as_ptr()as usize;
        if start<base||start>=base+4096||start%2!=0{continue;}
        let name=string(std::slice::from_raw_parts(item.szName,(base+4096-start)/2));
        if let Some(v)=sensor_cpu(&name,item.FmtValue.Anonymous.doubleValue){best=Some(best.unwrap_or(v).max(v));}
    }
    best
}
impl Counters{
    unsafe fn setup(&mut self,mask:u32){
        if mask==self.mask{return;}
        *self=Self::default();self.mask=mask;
        if mask==0||PdhOpenQueryW(null(),0,&mut self.query)!=0{return;}
        if mask&(1<<29)!=0{
            self.thermal=add(self.query,r"\Thermal Zone Information(*)\Temperature");
        }
        if mask&(1<<28)!=0{
            self.watts=add(self.query,r"\Energy Meter(RAPL_Package0_PKG)\Power");
        }
        if mask&(1<<27)!=0{
            self.freq=add(self.query,r"\Processor Information(_Total)\Processor Frequency");
            self.perf=add(self.query,r"\Processor Information(_Total)\% Processor Performance");
        }
        if mask&(1<<26)!=0{
            for i in 0..GetActiveProcessorCount(0).min(64){
                self.cores.push(add(self.query,&format!(r"\Processor({i})\% Processor Time")));
            }
        }
        for d in 0..26{if mask&(1<<d)!=0{
            for(j,k)in ["% Idle Time","Disk Read Bytes/sec","Disk Write Bytes/sec"].iter().enumerate(){
                self.disks[d][j]=add(self.query,&format!(r"\LogicalDisk({}:)\{k}",(65+d as u8)as char));
            }
        }}
    }
    unsafe fn collect(&mut self,f:&mut Frame,mask:u32,nominal:f64){
        self.setup(mask);if self.query.is_null()||PdhCollectQueryData(self.query)!=0{return;}
        if mask&(1<<29)!=0&&f.ct<0.&&!self.thermal.is_null(){
            if let Some(v)=named_temperature(self.thermal){f.ct=v;f.source="Windows";}
        }
        if mask&(1<<27)!=0{
            f.mhz=value(self.freq);let speed=value(self.perf);if nominal>0.&&speed>0.{f.mhz=nominal*speed/100.;}
            f.core=self.cores.iter().map(|&c|value(c)).collect();
            if mask&(1<<28)!=0{
                let watts=value(self.watts)/1000.;if (0.01..2000.).contains(&watts){f.watts=watts;}
            }
        }
        for d in 0..26{if mask&(1<<d)!=0{
            let v=self.disks[d];let idle=value(v[0]);f.activity[d]=if idle<0.{-1.}else{(100.-idle).clamp(0.,100.)};
            f.read[d]=value(v[1]);f.write[d]=value(v[2]);
        }}
    }
}
#[derive(Default,Copy,Clone)]
struct Age {born:u64,work:u64,read:u64,write:u64}
#[derive(Default)]
pub struct ProcessCache{batch:batch::Batch,grouped:bool,retry:u64,stamp:u64,previous:HashMap<u32,Age>,pub rows:Vec<ProcessInfo>,ready:bool}
fn ticks(x:FILETIME)->u64{((x.dwHighDateTime as u64)<<32)|x.dwLowDateTime as u64}
fn merge(groups:&mut HashMap<String,ProcessInfo>,mut p:ProcessInfo){
    let key=p.name.to_lowercase();
    let row=groups.entry(key).or_insert_with(||ProcessInfo{name:std::mem::take(&mut p.name),..Default::default()});
    row.gpu+=p.gpu;row.net+=p.net;row.count+=1;row.ram=row.ram.saturating_add(p.ram);row.cpu+=p.cpu;row.read+=p.read;row.write+=p.write;
}
impl ProcessCache{
    pub fn warm(&self)->bool{self.ready}
    unsafe fn individual(mut append:impl FnMut(u32,String,u64,Age))->bool{
        let snap=CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS,0);
        if snap==INVALID_HANDLE_VALUE{return false;}
        let mut e=PROCESSENTRY32W{dwSize:size_of::<PROCESSENTRY32W>()as u32,..Default::default()};
        let mut ok=Process32FirstW(snap,&mut e);
        while ok!=0{
            let id=e.th32ProcessID;
            let name=string(&e.szExeFile);ok=Process32NextW(snap,&mut e);
            if id<4||name.is_empty(){continue;}
            let handle=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,0,id);if handle.is_null(){continue;}
            let mut ram=0;
            let mut mem=PROCESS_MEMORY_COUNTERS_EX2{cb:size_of::<PROCESS_MEMORY_COUNTERS_EX2>()as u32,..Default::default()};
            let addr=(&mut mem as *mut PROCESS_MEMORY_COUNTERS_EX2).cast();
            if K32GetProcessMemoryInfo(handle,addr,mem.cb)!=0{
                // Shared pages should not be billed to every process in a browser.
                ram=mem.PrivateWorkingSetSize as u64;
            }else{
                mem.cb=size_of::<PROCESS_MEMORY_COUNTERS>()as u32;
                if K32GetProcessMemoryInfo(handle,addr,mem.cb)!=0{ram=mem.WorkingSetSize as u64;}
            }
            let (mut birth,mut exit,mut kernel,mut user)=(FILETIME::default(),FILETIME::default(),FILETIME::default(),FILETIME::default());
            GetProcessTimes(handle,&mut birth,&mut exit,&mut kernel,&mut user);
            let mut io=IO_COUNTERS::default();GetProcessIoCounters(handle,&mut io);
            let age=Age{born:ticks(birth),work:ticks(kernel)+ticks(user),read:io.ReadTransferCount,write:io.WriteTransferCount};
            CloseHandle(handle);
            append(id,name.trim_end_matches(".exe").to_owned(),ram,age);
        }
        CloseHandle(snap);true
    }
    unsafe fn update(&mut self,ms:u64,gpu:&HashMap<u32,f64>,net:&HashMap<u32,f64>){
        let seconds=ms.saturating_sub(self.stamp)as f64*0.001;
        let cpu_count=GetActiveProcessorCount(u16::MAX).max(1)as f64;
        let mut current=HashMap::with_capacity(self.previous.len().max(64));
        let mut groups=HashMap::with_capacity(self.rows.len().max(32));
        let valid=self.stamp>0&&(0.001..20.).contains(&seconds);
        let mut grouped=ms>=self.retry;
        loop{
            let ready=valid&&grouped==self.grouped;
            let mut append=|id:u32,name:String,ram:u64,age:Age|{
                let mut proc=ProcessInfo{name,ram,gpu:*gpu.get(&id).unwrap_or(&0.),net:*net.get(&id).unwrap_or(&0.),..Default::default()};
                if ready{if let Some(old)=self.previous.get(&id).filter(|o|o.born==age.born&&o.born!=0){
                    proc.cpu=age.work.saturating_sub(old.work)as f64/(seconds*100000.*cpu_count);
                    proc.read=age.read.saturating_sub(old.read)as f64/seconds;
                    proc.write=age.write.saturating_sub(old.write)as f64/seconds;
                }}
                current.insert(id,age);merge(&mut groups,proc);
            };
            if grouped{
                if self.batch.read(&mut append).is_none(){
                    // A provider can disappear on a live Windows update. Discard incomplete rows.
                    grouped=false;self.retry=ms+300000;current.clear();groups.clear();continue;
                }
            }else if !Self::individual(&mut append){return;}
            self.ready=ready;self.grouped=grouped;
            self.stamp=ms;self.previous=current;self.rows=groups.into_values().collect();break;
        }
    }
    pub fn list(&self,id:usize,n:usize)->Vec<ProcessInfo>{
        let score=|r:&ProcessInfo|match id{GPU=>r.gpu,NET=>r.net,RAM=>r.ram as f64,DISK=>r.read+r.write,_=>r.cpu};
        let mut top:Vec<_>=self.rows.iter().filter(|r|score(r)>0.).collect();
        let compare=|a:&&ProcessInfo,b:&&ProcessInfo|score(b).total_cmp(&score(a)).then(a.name.cmp(&b.name));
        if top.len()>n{top.select_nth_unstable_by(n,compare);top.truncate(n);}
        top.sort_unstable_by(compare);
        top.into_iter().take(n).cloned().collect()
    }
}

include!("volumes.rs");
pub struct Collector{
    network:netdata::NetData,volumes:Volumes,
    vendor:crate::driver::Driver,graphics:crate::gpu::Adapter,disk:Counters,cpu:Counters,probe_next:u64,perf_next:u64,info:(f64,u32,u32),net_next:u64,net_id:u32,
    nominal:f64,ip:String,avg:[f64;3],prev:u64,process:ProcessCache,
}
impl Default for Collector{
    fn default()->Self{
        let mut nominal=0u32;let mut size=4;
        unsafe{RegGetValueW(HKEY_LOCAL_MACHINE,wide(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0").as_ptr(),
            wide("~MHz").as_ptr(),RRF_RT_REG_DWORD,null_mut(),(&mut nominal as *mut u32).cast(),&mut size);}
        Self{network:Default::default(),volumes:Default::default(),vendor:Default::default(),graphics:Default::default(),disk:Default::default(),cpu:Default::default(),probe_next:0,perf_next:0,info:(-1.,0,0),net_next:0,net_id:0,
          nominal:nominal as f64,ip:String::new(),avg:[-1.;3],prev:0,process:Default::default()}
    }
}
impl Collector{
    pub fn cool(&mut self){self.vendor.close();}
    pub fn reset(&mut self){
        self.vendor=Default::default();
        self.prev=0;self.probe_next=0;self.perf_next=0;self.info=(-1.,0,0);self.net_next=0;self.volumes.next=0;
        self.graphics=crate::gpu::Adapter::default();self.process=ProcessCache::default();self.cpu=Counters::default();self.disk=Counters::default();
        sensors::reset_samples();
    }
    pub fn grouped(&self)->bool{self.process.grouped}
    pub fn cold(&self)->bool{!self.process.warm()}
    pub fn cached(&self,count:usize)->[Vec<ProcessInfo>;5]{
        [self.process.list(CPU,count),self.process.list(RAM,count),self.process.list(DISK,count),self.process.list(GPU,count),self.process.list(NET,count)]
    }
    pub fn read(&mut self,p:&Prefs,open:usize,reset:bool,fast:bool)->Frame{
        if reset{self.reset();}
        let ms=tick();let mut f=Frame{ms,uptime:ms/1000,..Default::default()};
        let all=open==ALL||p.has(ALL)||p[Mode]==3;
        let details=matches!(open,SENSOR|POWER)||open==ALL;
        let gpu=p.has(GPU)||p.has(SENSOR)||p.has(POWER)||details||all||open==GPU||p.on(AlertGpu)||open==CPU&&p.on(Summary);
        let disks=p.has(DISK)||open==DISK||all||p.on(AlertDisk);
        let net=p.has(NET)||open==NET||all||p.on(AlertNet);
        let adapter=if net{unsafe{link(p[Adapter])}}else{None};
        let mask=u32::from(gpu)|(u32::from(p.on(GpuFreq)||details)<<1)|(u32::from(p[Fan]==1||details)<<2)
            |(u32::from(p[Fan]==2||details)<<3)|(u32::from(details)<<4)|(u32::from(net)<<5);
        f.raw=sensors::sample(mask,adapter.as_ref().map(|r|(r.InterfaceIndex,r.InOctets,r.OutOctets)));
        if gpu{
            let need_apps=open==GPU&&p.on(GpuApps)||p.on(AlertGpu)&&!p.on(Privacy)&&p.rules.iter().any(|r|r.metric==3&&(f.gpu<0.||f.gpu>=r.level as f64));
            self.graphics.supplement(&mut f,mask|if need_apps{256}else{0});
            if self.graphics.wants_driver(&f,mask,open==POWER){
                let power_only=open==POWER&&f.gpu>=0.&&f.vram>=0.&&f.temp>0.&&f.fan>=0.&&f.rpm>=0.&&f.clock>=0.;
                if let Some(other)=self.vendor.read(ms,mask,power_only){
                if f.raw.gpu<0.{f.raw.gpu=other.gpu;}
                if f.raw.vram<0.{f.raw.vram=other.vram;f.raw.used=other.used;}
                if f.raw.limit<=0.{f.raw.limit=other.limit;f.raw.target=other.target;}
                if f.raw.temp<=0.{f.raw.temp=other.temp;}
                if f.raw.fan<0.{f.raw.fan=other.fan;}
                if f.raw.rpm<0.{f.raw.rpm=other.rpm;}
                if f.raw.clock<0.{f.raw.clock=other.clock;}
                f.raw.power=other.power;
                }
            }else{self.vendor.close();}
        }else{self.vendor.close();}
        f.gpu_target=f.target;
        if let Some(a)=adapter{
            f.index=a.InterfaceIndex;f.adapter=string(&a.Alias);f.mbps=a.ReceiveLinkSpeed as f64/1e6;
            if open==NET{unsafe{self.network.read(&mut f,p);}}
            if matches!(open,NET|ALL)&&p.on(Lan)&&!p.on(Privacy){
                if f.index!=self.net_id||ms>=self.net_next{
                    self.net_id=f.index;self.ip=unsafe{local_ip(f.index)};self.net_next=ms+30000;
                }
                f.ip.clone_from(&self.ip);
            }
        }
        if disks{self.volumes.poll(&mut f,p,open==DISK&&p.on(Remote));}
        if ms>=self.probe_next&&(p.on(CpuTemp)||details||p.has(SENSOR))&&!unsafe{shared_temperature(&mut f)}{self.probe_next=ms+30000;}
        let mask=if disks&&(p.on(Speed)||p.on(Activity)||open==DISK){f.drives(p).fold(0u32,|mask,i|mask|(1<<i))}else{0};
        unsafe{
            if p.on(Frequency)||details||open==CPU||p.on(CpuTemp){
                let bits=(u32::from(p.on(CpuTemp)||details)<<29)|(1<<27)|(u32::from(open==CPU&&p.on(Cores))<<26)|(u32::from(open==POWER)<<28);
                self.cpu.collect(&mut f,bits,self.nominal);
            }
            if mask!=0{self.disk.collect(&mut f,mask,self.nominal);}else{self.disk.setup(0);}
            if f.cpu>=0.{
                let gap=ms.saturating_sub(self.prev)as f64*0.001;
                for(i,window)in [60.,300.,900.].into_iter().enumerate(){
                    if self.avg[i]<0.||self.prev==0||gap>30.{self.avg[i]=f.cpu;}
                    else{self.avg[i]+=(f.cpu-self.avg[i])*(1.-(-gap/window).exp());}
                }
            }
            f.avg=self.avg;self.prev=ms;
            let mut status=SYSTEM_POWER_STATUS::default();
            if GetSystemPowerStatus(&mut status)!=0{
                f.ac=status.ACLineStatus!=0;f.saver=status.SystemStatusFlag==1;
                if status.BatteryFlag&128==0&&status.BatteryLifePercent<=100{
                    f.battery=status.BatteryLifePercent as f64;f.remaining=status.BatteryLifeTime as i32;
                }
            }
            // The totals below are auxiliary labels. Live ranking and headline RAM
            // still update on every requested sample.
            if (open==RAM||open==CPU&&p.on(Counts))&&ms>=self.perf_next{
                let mut perf=PERFORMANCE_INFORMATION{cb:size_of::<PERFORMANCE_INFORMATION>()as u32,..Default::default()};
                if K32GetPerformanceInfo(&mut perf,perf.cb)!=0{
                    self.info=((perf.SystemCache*perf.PageSize)as f64,perf.ProcessCount,perf.ThreadCount);
                }
                self.perf_next=ms+5000;
            }
            if matches!(open,CPU|RAM){(f.cache,f.total_procs,f.threads)=self.info;}
            // Collect private working sets and CPU deltas only while a matching rule is over its limit.
            let mut context=[false;3];
            if !p.on(Privacy)&&p.rules.iter().any(|r|r.valid()){
                for rule in p.rules.iter().filter(|r|r.valid()&&r.metric<=3){
                    let i=rule.metric as usize-1;
                    context[i]|=[f.cpu,f.mem(),f.gpu][i]>=rule.level as f64;
                }
            }
            if open==RAM||p.apps(open)||context.contains(&true){
                if ms.saturating_sub(self.process.stamp)>=if fast{140}else{500}{let net=if open==NET{self.network.apps(&mut f)}else{HashMap::new()};self.process.update(ms,&f.gpu_pids,&net);}
                if open==RAM&&self.process.grouped&&ms.saturating_sub(self.process.stamp)<600{
                    let bytes=self.process.rows.iter().map(|r|r.ram as f64).sum::<f64>();
                    if bytes>0.&&bytes<=f.ram{f.private_ram=bytes;}
                }
                if ms.saturating_sub(self.process.stamp)<600{
                    for (i,id) in [CPU,RAM,GPU].into_iter().enumerate(){
                        if context[i]{f.processes.extend(self.process.list(id,1));}
                    }
                }
                f.ranking_ready=self.process.stamp>0&&(open==RAM||self.process.warm());
            }else if self.process.stamp!=0&&ms.saturating_sub(self.process.stamp)>30000{self.process=ProcessCache::default();}
        }
        f
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn named_thermal_zones(){
        assert_eq!(sensor_cpu(r"\_TZ.TZ00",313.),None);
        assert_eq!(sensor_cpu(r"\_TZ.CPU0",318.15),Some(45.));
        assert_eq!(sensor_cpu("GPU",330.),None);assert_eq!(sensor_cpu("CPU",0.),None);
    }
    #[test]fn temperatures(){
        let mut b=[0u8;3208];let mut f=Frame::default();assert!(!decode_temp(&b,&mut f));
        b[1536]=2;b[1540]=1;b[1024]=100;
        b[1544..1548].copy_from_slice(&43f32.to_le_bytes());b[1548..1552].copy_from_slice(&58f32.to_le_bytes());
        assert!(decode_temp(&b,&mut f));assert_eq!(f.ct,58.);
        b[2685]=1;let mut g=Frame::default();assert!(decode_temp(&b,&mut g));assert_eq!(g.ct,57.);
    }
    #[test]fn grouped_before_sort(){
        let mut rows=HashMap::new();
        for(name,ram)in [("Chrome",70),("chrome",50),("Music",90)]{
            merge(&mut rows,ProcessInfo{name:name.to_owned(),ram,..Default::default()});
        }
        let c=ProcessCache{rows:rows.into_values().collect(),..Default::default()};
        let v=c.list(RAM,5);assert_eq!(v.len(),2);assert_eq!((v[0].ram,v[0].count),(120,2));
    }
}
