// Tars - Lecture temporaire du pilote NVIDIA, isolée du processus de la barre - 29/12/2026 - Nicolas Richard
use crate::model::Frame;
use std::{io::{Read,Write},time::Duration,process::{Child,Command,Stdio},os::windows::{process::CommandExt,io::AsRawHandle},sync::mpsc::{sync_channel,Receiver}};
use windows_sys::Win32::System::Threading::{CREATE_NO_WINDOW,WaitForSingleObject};

// Some NVIDIA installations keep the vendor DLLs pinned even after nvmlShutdown
// and FreeLibrary. Use the same binary on demand and a private pair of inherited
// pipes. No polling, persistent service, file or network endpoint.
type Wire=[u8;80];
fn encode(f:&sensors::Frame)->Wire{
    let mut out=[0u8;80];
    for (to,x) in out.chunks_exact_mut(8).zip([f.gpu,f.used,f.vram,f.temp,f.fan,f.rpm,f.limit,f.target,f.clock,f.power]){
        to.copy_from_slice(&x.to_le_bytes());
    }
    out
}
fn decode(b:Wire)->Option<sensors::Frame>{
    let mut f=Frame::default().raw;
    let items=[&mut f.gpu,&mut f.used,&mut f.vram,&mut f.temp,&mut f.fan,&mut f.rpm,&mut f.limit,&mut f.target,&mut f.clock,&mut f.power];
    for (value,bytes)in items.into_iter().zip(b.chunks_exact(8)){
        *value=f64::from_le_bytes(bytes.try_into().ok()?);
        if !value.is_finite(){return None;}
    }
    Some(f)
}
pub fn serve(){
    use std::io::{stdin,stdout};
    use windows_sys::Win32::Storage::FileSystem::{GetFileType,FILE_TYPE_PIPE};
    let (input,output)=(stdin(),stdout());
    if unsafe{GetFileType(input.as_raw_handle())!=FILE_TYPE_PIPE||GetFileType(output.as_raw_handle())!=FILE_TYPE_PIPE}{return;}
    let (mut r,mut w)=(input.lock(),output.lock());
    let mut data=[0u8;1];
    while r.read_exact(&mut data).is_ok(){
        let mask=data[0]as u32;
        if mask&1==0||mask&!63!=0{break;}
        let mut f=Frame::default().raw;
        sensors::driver_data(&mut f,mask);
        if w.write_all(&encode(&f)).is_err()||w.flush().is_err(){break;}
    }
    sensors::release_driver();
}
struct Reader{child:Child,data:Receiver<Wire>}
impl Reader{
    fn connect()->Option<Self>{
        let mut child=Command::new(std::env::current_exe().ok()?).arg("--sensor")
            .creation_flags(CREATE_NO_WINDOW).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
        let mut pipe=child.stdout.take()?;
        let (tx,data)=sync_channel(1);
        std::thread::Builder::new().name("Tars GPU".into()).spawn(move||{
            let mut b=[0u8;80];
            while pipe.read_exact(&mut b).is_ok(){if tx.send(b).is_err(){break;}}
        }).ok()?;
        Some(Self{child,data})
    }
    fn request(&mut self,mask:u8)->Option<sensors::Frame>{
        self.child.stdin.as_mut()?.write_all(&[mask]).ok()?;
        decode(self.data.recv_timeout(Duration::from_millis(650)).ok()?)
    }
}
impl Drop for Reader{
    fn drop(&mut self){
        self.child.stdin.take();
        // Never block the graphical thread. Only this process's own child is handled.
        if unsafe{WaitForSingleObject(self.child.as_raw_handle(),350)}==258{
            let _=self.child.kill();
        }
        let _=self.child.try_wait();
    }
}
#[derive(Default)]
pub struct Driver{reader:Option<Reader>,retry:u64}
impl Driver{
    pub fn close(&mut self){self.reader=None;}
    pub fn read(&mut self,ms:u64,mask:u32,only_power:bool)->Option<sensors::Frame>{
        if ms<self.retry{return None;}
        if self.reader.is_none(){self.reader=Reader::connect();}
        let result=self.reader.as_mut().and_then(|r|r.request(if only_power{49}else{(mask&31)as u8}));
        if result.as_ref().is_none_or(|f|f.power<0.&&f.temp<0.&&f.vram<0.&&f.gpu<0.){
            self.close();self.retry=ms+300000;return None;
        }
        result
    }
}
#[cfg(test)]
mod tests{
    #[test]fn no_stale_data(){
        let mut f=crate::model::Frame::default().raw;
        f.temp=44.5;f.power=22.8;f.vram=6442450944.;
        let result=super::decode(super::encode(&f)).unwrap();
        assert_eq!((result.temp,result.power,result.vram,result.fan),(44.5,22.8,6442450944.,-1.));
        f.temp=f64::NAN;assert!(super::decode(super::encode(&f)).is_none());
    }
}
