// Tars - Lecture groupée de Process V2 sans ouvrir chaque processus - 29/12/2026 - Nicolas Richard
use super::{wide,Age};
use std::{mem::{offset_of,size_of},ptr::null_mut,collections::HashMap,sync::OnceLock};
use windows_sys::Win32::{System::{Performance::*,Registry::*},Foundation::{ERROR_MORE_DATA,ERROR_SUCCESS}};

// Read the English counter index once. V2 indexes depend on the machine and the
// language of the active performance provider is not necessarily English.
struct Catalog{object:u32,query:Vec<u16>,names:HashMap<u32,usize>}
const NAMES:[&str;6]=["Process ID","Elapsed Time","% Processor Time","Working Set - Private","IO Read Bytes/sec","IO Write Bytes/sec"];
fn index(units:&[u16])->Option<u32>{
    if units.is_empty(){return None;}
    units.iter().try_fold(0u32,|v,&c|{
        let digit=c.checked_sub(48)?;if digit>9{return None;}
        v.checked_mul(10)?.checked_add(digit.into())
    })
}
fn catalog()->Option<&'static Catalog>{
    static ALL:OnceLock<Option<Catalog>>=OnceLock::new();
    ALL.get_or_init(||unsafe{
        let key=wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Perflib\009");
        let value=wide("Counter");let mut size=0;
        let get=|buf:*mut u8,len:&mut u32|RegGetValueW(HKEY_LOCAL_MACHINE,key.as_ptr(),value.as_ptr(),RRF_RT_REG_MULTI_SZ,null_mut(),buf.cast(),len);
        if get(null_mut(),&mut size)!=ERROR_SUCCESS||!(8..=8388608).contains(&size){return None;}
        let mut data=vec![0u16;size as usize/2+2];
        if get(data.as_mut_ptr().cast(),&mut size)!=ERROR_SUCCESS{return None;}
        let mut items=data.split(|v|*v==0);let mut object=0;let mut names=HashMap::new();
        while let (Some(key),Some(v))=(items.next(),items.next()){
            let Some(id)=index(key)else{continue;};
            if v.iter().copied().eq("Process V2".encode_utf16()){object=id;}
            if let Some(i)=NAMES.iter().position(|name|name.len()==v.len()&&v.iter().copied().eq(name.encode_utf16())){names.insert(id,i);}
        }
        (object!=0&&names.len()>=NAMES.len()).then(||Catalog{object,query:wide(&object.to_string()),names})
    }).as_ref()
}
fn word(buf:&[u8],pos:usize)->Option<u32>{Some(u32::from_le_bytes(buf.get(pos..pos+4)?.try_into().ok()?))}
fn part(buf:&[u8],pos:usize)->Option<usize>{word(buf,pos).map(|w|w as usize)}
fn sized(b:&[u8],min:usize)->Option<&[u8]>{
    let n=part(b,0)?;
    (n>=min).then_some(())?;b.get(..n)
}
#[derive(Clone,Copy,Default)]
struct Metric{offset:usize,size:usize}
impl Metric{
    fn number(self,bytes:&[u8])->Option<u64>{
        match self.size{
            4=>word(bytes,self.offset).map(u64::from),
            8=>Some(u64::from_le_bytes(bytes.get(self.offset..self.offset+8)?.try_into().ok()?)),
            _=>None,
        }
    }
}
fn object<'a>(buf:&'a [u8],key:u32)->Option<&'a [u8]>{
    if buf.get(..8)?!=b"P\0E\0R\0F\0"{return None;}
    let mut pos=part(buf,offset_of!(PERF_DATA_BLOCK,HeaderLength))?;
    let len=part(buf,offset_of!(PERF_DATA_BLOCK,TotalByteLength))?;
    let body=buf.get(..len)?;
    for _ in 0..part(buf,offset_of!(PERF_DATA_BLOCK,NumObjectTypes))?.min(128){
        let item=sized(body.get(pos..)?,size_of::<PERF_OBJECT_TYPE>())?;
        if word(item,offset_of!(PERF_OBJECT_TYPE,ObjectNameTitleIndex))?==key{return Some(item);}
        pos+=item.len();
    }
    None
}
fn decode(buf:&[u8],defs:&Catalog,mut append:impl FnMut(u32,String,u64,Age))->Option<usize>{
    let obj=object(buf,defs.object)?;
    let count=part(obj,offset_of!(PERF_OBJECT_TYPE,NumInstances))?;
    let fields=part(obj,offset_of!(PERF_OBJECT_TYPE,NumCounters))?;
    if !(1..=65536).contains(&count)||!(6..=256).contains(&fields){return None;}
    let mut metrics=[Metric::default();6];
    let mut pos=part(obj,offset_of!(PERF_OBJECT_TYPE,HeaderLength))?;
    let instances=part(obj,offset_of!(PERF_OBJECT_TYPE,DefinitionLength))?;
    for _ in 0..fields{
        let def=sized(obj.get(pos..instances)?,size_of::<PERF_COUNTER_DEFINITION>())?;
        if let Some(&i)=defs.names.get(&word(def,offset_of!(PERF_COUNTER_DEFINITION,CounterNameTitleIndex))?){
            metrics[i]=Metric{offset:part(def,offset_of!(PERF_COUNTER_DEFINITION,CounterOffset))?,size:part(def,offset_of!(PERF_COUNTER_DEFINITION,CounterSize))?};
        }
        pos+=def.len();
    }
    if metrics.iter().any(|f|f.offset<4||!matches!(f.size,4|8)){return None;}
    pos=instances;
    let mut visible=0;let mut name=[0u16;520];
    for _ in 0..count{
        let h=sized(obj.get(pos..)?,size_of::<PERF_INSTANCE_DEFINITION>())?;
        let start=part(h,offset_of!(PERF_INSTANCE_DEFINITION,NameOffset))?;
        let len=part(h,offset_of!(PERF_INSTANCE_DEFINITION,NameLength))?;
        let bytes=h.get(start..start+len)?;
        pos+=h.len();
        let data=sized(obj.get(pos..)?,4)?;pos+=data.len();
        let pid=u32::try_from(metrics[0].number(data)?).ok()?;
        if pid<4||len<2||len%2!=0||len>name.len()*2{continue;}
        for(out,pair)in name.iter_mut().zip(bytes.chunks_exact(2)){*out=u16::from_le_bytes([pair[0],pair[1]]);}
        let full=&name[..len/2];
        let full=full.strip_suffix(&[0]).unwrap_or(full);
        let Some(colon)=full.iter().rposition(|v|*v==58)else{continue;};
        if colon==0||index(&full[colon+1..])!=Some(pid){continue;}
        let title=String::from_utf16_lossy(&full[..colon]);
        let age=Age{born:metrics[1].number(data)?,work:metrics[2].number(data)?,read:metrics[4].number(data)?,write:metrics[5].number(data)?};
        append(pid,title,metrics[3].number(data)?,age);visible+=1;
    }
    (visible>0).then_some(visible)
}
#[derive(Default)]
pub(super) struct Batch{buffer:Vec<u8>}
impl Batch{
    pub(super) fn read(&mut self,append:impl FnMut(u32,String,u64,Age))->Option<usize>{
        let defs=catalog()?;
        if self.buffer.is_empty(){self.buffer.resize(128*1024,0);}
        loop{
            let mut size=self.buffer.len()as u32;
            let result=unsafe{RegQueryValueExW(HKEY_PERFORMANCE_DATA,defs.query.as_ptr(),null_mut(),null_mut(),self.buffer.as_mut_ptr(),&mut size)};
            match result{
                ERROR_MORE_DATA if self.buffer.len()<16*1024*1024=>self.buffer.resize(self.buffer.len()*2,0),
                ERROR_SUCCESS=>return decode(self.buffer.get(..size as usize)?,defs,append),
                _=>return None,
            }
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn bounds_and_identity(){
        assert_eq!(index(&[49,50]),Some(12));assert_eq!(index(&[49,58]),None);
        assert!(index(&[57;50]).is_none());assert!(sized(&[255;8],4).is_none());
        for len in 0..=96{let mut b=vec![0u8;len];if len>=8{b[..8].copy_from_slice(b"P\0E\0R\0F\0");}assert!(object(&b,2896).is_none());}
    }
    #[test]#[ignore="Vérification physique sur Windows 11 avec Process V2"]
    fn process_timings(){
        use std::{time::Instant,thread::sleep,time::Duration};
        let mut batch=Batch::default();let mut times=vec![];let mut born=vec![];
        for _ in 0..21{
            let start=Instant::now();
            let count=batch.read(|id,_name,ram,age|{
                if id==std::process::id(){
                    assert!(ram>0&&age.born>0);born.push(age.born);
                }
            }).expect("Process V2");
            assert!(count>=1);
            times.push(start.elapsed().as_micros());
            sleep(Duration::from_millis(55));
        }
        eprintln!("cold={}us rows={} identity_span={}",times[0],born.len(),born.iter().max().unwrap()-born.iter().min().unwrap());
        times.sort_unstable();eprintln!("grouped p50={}us p95={}us",times[10],times[19]);
        assert_eq!(born.len(),21);
    }
}
