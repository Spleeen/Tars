// Tars - Mesures natives, fréquences et débits - 01/01/2027 - Nicolas Richard
use std::{
    ffi::{c_char, c_void},
    sync::Mutex,
    time::Instant,
};
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Frame {
    pub cpu: f64,
    pub ram: f64,
    pub total: f64,
    pub gpu: f64,
    pub temp: f64,
    pub used: f64,
    pub vram: f64,
    pub rx: f64,
    pub tx: f64,
    pub disks: [f64; 26],
    pub free: [f64; 26],
    pub clock: f64,
    pub fan: f64,
    pub limit: f64,
    pub rpm: f64,
    pub kernel: f64,
    pub power: f64,
    pub target: f64,
    pub rx_total: f64,
    pub tx_total: f64,
}
#[repr(C)]
#[derive(Default)]
struct Memory {
    len: u32,
    load: u32,
    phys: u64,
    avail: u64,
    rest: [u64; 5],
}
#[link(name = "kernel32")]
extern "system" {
    fn GetSystemTimes(i: *mut u64, k: *mut u64, u: *mut u64) -> i32;
    fn GlobalMemoryStatusEx(m: *mut Memory) -> i32;
    fn LoadLibraryExW(p: *const u16, res: *mut c_void, flags: u32) -> usize;
    fn FreeLibrary(m:usize)->i32;
    fn GetProcAddress(m: usize, p: *const c_char) -> usize;
}
#[derive(Default)]
struct Meter {
    last: Option<(Instant, u32, u64, u64)>,
    prev: Option<(u64, u64, u64)>,
    frame: Frame,
    nv: usize,
    device: usize,
    tried: bool,
}
static STATE: Mutex<Option<Meter>> = Mutex::new(None);
fn delta(a: u64, b: u64, dt: f64) -> f64 {
    if dt <= 0. || b < a {
        -1.
    } else {
        (b - a) as f64 / dt
    }
}
fn load(prev: (u64, u64), now: (u64, u64)) -> f64 {
    if now.1 <= prev.1 || now.0 < prev.0 {
        return -1.;
    }
    (100. - 100. * (now.0 - prev.0) as f64 / (now.1 - prev.1) as f64).clamp(0., 100.)
}
macro_rules! nv {($m:expr,$name:literal,$ty:ty,$($arg:expr),*)=>{{
 let ptr=GetProcAddress($m,concat!($name,"\0").as_ptr().cast());
 if ptr==0{-1}else{let f: $ty=std::mem::transmute(ptr);f($($arg),*)}
}}}
impl Meter {
    unsafe fn new() -> Self {
        Self::default()
    }
    unsafe fn gpu(&mut self){
        let s=self;s.tried=true;
        let p: Vec<u16> = "nvml.dll\0".encode_utf16().collect();
        s.nv = LoadLibraryExW(p.as_ptr(), std::ptr::null_mut(), 0x800);
        if s.nv != 0 && nv!(s.nv, "nvmlInit_v2", extern "C" fn() -> i32,) == 0 {
            nv!(
                s.nv,
                "nvmlDeviceGetHandleByIndex_v2",
                extern "C" fn(u32, *mut usize) -> i32,
                0,
                &mut s.device
            );
        }
    }
    unsafe fn gpu_values(&mut self,mask:u32,f:&mut Frame){
        if !self.tried{self.gpu();}
        if self.device != 0 && mask & 1 != 0 {
            let mut val = 0u32;
            if mask & 16 != 0 && nv!(self.nv,"nvmlDeviceGetPowerUsage",extern "C" fn(usize,*mut u32)->i32,self.device,&mut val)==0{
                f.power=val as f64/1000.;
            }
            if mask&32!=0{return;}
            if mask & 2 != 0
                && nv!(
                    self.nv,
                    "nvmlDeviceGetClockInfo",
                    extern "C" fn(usize, u32, *mut u32) -> i32,
                    self.device,
                    0,
                    &mut val
                ) == 0
            {
                f.clock = val as f64;
            }
            if mask & 4 != 0
                && nv!(
                    self.nv,
                    "nvmlDeviceGetFanSpeed",
                    extern "C" fn(usize, *mut u32) -> i32,
                    self.device,
                    &mut val
                ) == 0
            {
                f.fan = val as f64;
            }
            if nv!(
                self.nv,
                "nvmlDeviceGetTemperatureThreshold",
                extern "C" fn(usize, u32, *mut u32) -> i32,
                self.device,
                1,
                &mut val
            ) == 0
            {
                f.limit = val as f64;
            }
            let mut speed = [0x0100000cu32, 0, 0];
            if mask & 8 != 0
                && nv!(
                    self.nv,
                    "nvmlDeviceGetFanSpeedRPM",
                    extern "C" fn(usize, *mut u32) -> i32,
                    self.device,
                    speed.as_mut_ptr()
                ) == 0
            {
                f.rpm = speed[2] as f64;
            }
            if nv!(
                self.nv,
                "nvmlDeviceGetTemperatureThreshold",
                extern "C" fn(usize, u32, *mut u32) -> i32,
                self.device,
                3,
                &mut val
            ) == 0
            {
                f.target = val as f64;
            }
            let mut util = [0u32; 2];
            let mut mem = [0u64; 3];
            let mut temp = 0u32;
            if nv!(
                self.nv,
                "nvmlDeviceGetUtilizationRates",
                extern "C" fn(usize, *mut u32) -> i32,
                self.device,
                util.as_mut_ptr()
            ) == 0
            {
                f.gpu = util[0] as f64;
            }
            if nv!(
                self.nv,
                "nvmlDeviceGetMemoryInfo",
                extern "C" fn(usize, *mut u64) -> i32,
                self.device,
                mem.as_mut_ptr()
            ) == 0
            {
                f.used = mem[2] as f64;
                f.vram = mem[0] as f64;
            }
            if nv!(
                self.nv,
                "nvmlDeviceGetTemperature",
                extern "C" fn(usize, u32, *mut u32) -> i32,
                self.device,
                0,
                &mut temp
            ) == 0
            {
                f.temp = temp as f64;
            }
        }
        

    }
    unsafe fn release_gpu(&mut self){
        if self.nv!=0{
            if self.device!=0{nv!(self.nv,"nvmlShutdown",extern "C" fn()->i32,);}
            FreeLibrary(self.nv);self.nv=0;self.device=0;self.tried=false;
        }
    }
    unsafe fn poll(&mut self, _mask: u32, interface: Option<(u32,u64,u64)>) {
        let f = &mut self.frame;
        let now = Instant::now();
        let (mut i, mut k, mut u) = (0, 0, 0);
        f.cpu = -1.;
        f.kernel = -1.;
        if GetSystemTimes(&mut i, &mut k, &mut u) != 0 {
            let t = (i, k + u, k.saturating_sub(i));
            if let Some(p) = self.prev.replace(t) {
                f.cpu = load((p.0, p.1), (t.0, t.1));
                if f.cpu >= 0. && t.2 >= p.2 {
                    f.kernel = (100. * (t.2 - p.2) as f64 / (t.1 - p.1) as f64).clamp(0., f.cpu);
                }
            }
        }
        let mut m = Memory::default();
        m.len = std::mem::size_of::<Memory>() as u32;
        if GlobalMemoryStatusEx(&mut m) != 0 {
            f.ram = (m.phys - m.avail) as f64;
            f.total = m.phys as f64;
        }
        f.gpu = -1.;
        f.temp = -1.;
        f.used = -1.;
        f.vram = -1.;
        f.clock = -1.;
        f.fan = -1.;
        f.limit = -1.;
        f.rpm = -1.;
        f.power = -1.;
        f.target = -1.;
        f.rx = -1.;
        f.tx = -1.;
        f.rx_total = -1.;
        f.tx_total = -1.;
        if let Some((id,rx,tx)) = interface {
            f.rx_total = rx as f64;
            f.tx_total = tx as f64;
            if let Some((t, old, a, b)) = self.last.replace((now, id, rx, tx)) {
                let secs = (now - t).as_secs_f64();
                if id == old && secs < 15. {
                    f.rx = delta(a, rx, secs);
                    f.tx = delta(b, tx, secs);
                }
            }
        } else {
            self.last = None;
        }
    }
}
pub fn driver_data(f:&mut Frame,mask:u32){
    let mut m=STATE.lock().unwrap_or_else(|e|e.into_inner());
    unsafe{m.get_or_insert_with(||Meter::new()).gpu_values(mask,f);}
}
pub fn release_driver(){
    let mut m=STATE.lock().unwrap_or_else(|e|e.into_inner());
    if let Some(v)=m.as_mut(){unsafe{v.release_gpu();}}
}
pub fn sample(mask:u32,interface:Option<(u32,u64,u64)>)->Frame {
    let mut m=STATE.lock().unwrap_or_else(|e|e.into_inner());
    unsafe {
        let s=m.get_or_insert_with(||Meter::new());
        s.poll(mask,interface);s.frame
    }
}
// Windowed rates never bridge a suspended, disconnected, or replaced adapter.
pub fn reset_samples() {
    if let Some(m) = STATE.lock().unwrap().as_mut() {
        m.last = None;
        m.prev = None;
        m.frame.disks.fill(0.);
        m.frame.free.fill(0.);
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_full_scale() {
        assert_eq!(load((0, 10), (0, 20)), 100.);
        assert_eq!(load((0, 0), (10, 10)), 0.);
        assert_eq!(load((0, 0), (0, 0)), -1.);
        assert_eq!(load((20, 30), (10, 40)), -1.);
        assert_eq!(load((20, 30), (22, 40)), 80.);
    }
    #[test]
    fn rate_resets() {
        assert_eq!(delta(80, 100, 2.), 10.);
        assert_eq!(delta(100, 80, 2.), -1.);
        assert_eq!(delta(80, 100, 0.), -1.);
        assert_eq!(delta(u64::MAX - 2, u64::MAX, 0.5), 4.);
    }
    #[test]
    fn inactive_features_are_not_samples() {
        unsafe {
            let mut m = Meter::default();
            m.poll(0,None);
            assert_eq!(m.frame.cpu, -1.);
            assert_eq!(m.frame.gpu, -1.);
            assert_eq!(m.frame.rx, -1.);
            assert!(m.frame.total > 0.);
            assert_eq!(m.frame.disks, [0.;26]);
        }
    }
}
