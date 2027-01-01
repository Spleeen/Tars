// Tars - Isolation des volumes amovibles ou lents - 01/01/2027 - Nicolas Richard
use std::sync::{atomic::{AtomicBool, Ordering}, mpsc};
use windows_sys::Win32::Storage::FileSystem::{
    GetLogicalDrives, GetDriveTypeW, GetDiskFreeSpaceExW,
};

static CHANGED: AtomicBool = AtomicBool::new(false);
pub fn devices_changed() {
    CHANGED.store(true, Ordering::Relaxed);
}

struct Capacity {
    size: u64,
    free: u64,
    name: String,
    network: bool,
}

fn capacity(i: usize, remote: bool) -> Option<Capacity> {
    let path = [65 + i as u16, 58, 92, 0];
    let (mut size, mut free) = (0, 0);
    let mut label = [0u16; 256];
    unsafe {
        let kind = GetDriveTypeW(path.as_ptr());
        if !matches!(kind, 2 | 3) && !(remote && kind == 4) {
            return None;
        }
        if GetDiskFreeSpaceExW(path.as_ptr(), null_mut(),
                               &mut size, &mut free) == 0 || size == 0 {
            return None;
        }
        if kind != 4 {
            GetVolumeInformationW(path.as_ptr(), label.as_mut_ptr(), 256,
                                   null_mut(), null_mut(), null_mut(), null_mut(), 0);
        }
        Some(Capacity { size, free, name: string(&label), network: kind == 4 })
    }
}

#[derive(Default)]
struct Volume {
    sample: Option<Capacity>,
    pending: Option<mpsc::Receiver<Option<Capacity>>>,
    discard: bool,
    due: u64,
    started: u64,
}

impl Volume {
    // Une seule requête en vol par lettre. Une réponse antérieure à un
    // retrait ne doit jamais être attribuée au prochain disque.
    fn invalidate(&mut self, due: u64) {
        self.sample = None;
        self.due = due;
        self.discard = self.pending.is_some();
    }
    fn receive(&mut self, now: u64) {
        let Some(rx) = &self.pending else { return };
        let result = match rx.try_recv() {
            Ok(data) => data,
            Err(mpsc::TryRecvError::Disconnected) => None,
            Err(mpsc::TryRecvError::Empty) => {
                if now.saturating_sub(self.started) > 5000 && !self.discard {
                    self.invalidate(now + 60000);
                }
                return;
            }
        };
        self.pending = None;
        if !self.discard {
            self.due = now + if result.as_ref().is_some_and(|x| !x.network) {
                30000
            } else { 60000 };
            self.sample = result;
        }
    }
}

#[derive(Default)]
struct Volumes {
    slots: [Volume; 26],
    allowed: u32,
    excluded: i32,
    remote: bool,
    next: u64,
    initialized: bool,
}

impl Volumes {
    fn reconcile(&mut self, bits: u32, excluded: i32, now: u64) {
        let allowed = bits & !(excluded as u32);
        for (i, slot) in self.slots.iter_mut().enumerate() {
            if (allowed ^ self.allowed) & (1 << i) != 0 {
                // Laisser un nouveau périphérique se stabiliser.
                slot.invalidate(if self.initialized { now + 2000 } else { now });
            }
        }
        self.initialized = true;
        self.allowed = allowed;
        self.excluded = excluded;
        self.next = now + 30000;
    }
    fn poll(&mut self, f: &mut Frame, p: &Prefs, remote: bool) {
        let now = f.ms;
        if CHANGED.swap(false, Ordering::Relaxed)
            || now >= self.next || self.excluded != p[Excluded] {
            self.reconcile(unsafe { GetLogicalDrives() }, p[Excluded], now);
        }
        for (i, slot) in self.slots.iter_mut().enumerate() {
            slot.receive(now);
            if self.allowed & (1 << i) == 0 { continue; }
            if remote && !self.remote && slot.sample.is_none() {
                slot.due = now;
            }
            if slot.pending.is_none() && now >= slot.due {
                let (tx, rx) = mpsc::sync_channel(1);
                slot.due = now + 60000;
                if std::thread::Builder::new().name("Tars volume".into())
                    .spawn(move || { let _ = tx.send(capacity(i, remote)); }).is_ok() {
                    slot.started = now;
                    slot.discard = false;
                    slot.pending = Some(rx);
                }
            }
            if let Some(cap) = &slot.sample {
                if cap.network && !remote { continue; }
                f.raw.disks[i] = cap.size as f64;
                f.raw.free[i] = cap.free as f64;
                f.labels[i].clone_from(&cap.name);
            }
        }
        self.remote = remote;
    }
}

#[cfg(test)]
mod volume_tests {
    use super::*;
    #[test]
    fn remove_while_pending_and_ignore_excluded() {
        let mut v = Volumes::default();
        v.reconcile(14, 2, 0);
        assert_eq!(v.allowed, 12);
        let (tx, rx) = mpsc::channel();
        v.slots[2].pending = Some(rx);
        v.slots[3].due = 30000;
        v.reconcile(8, 2, 1);
        v.reconcile(14, 2, 2);
        tx.send(Some(Capacity { size: 23, free: 0, name: String::new(),
                                network: false })).unwrap();
        v.slots[2].receive(3);
        assert!(v.slots[2].sample.is_none());
        assert_eq!(v.slots[2].due, 2002);
        assert_eq!(v.slots[3].due, 30000);
    }
    #[test]
    fn slow_volume_has_one_outstanding_request() {
        let mut slot = Volume::default();
        let (_tx, rx) = mpsc::channel();
        slot.pending = Some(rx);
        slot.receive(6000);
        assert!(slot.discard && slot.pending.is_some());
        assert_eq!(slot.due, 66000);
    }
}
