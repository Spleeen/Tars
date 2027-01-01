// Tars - Vérifications visuelles reproductibles, en mémoire - 01/01/2027 - Nicolas Richard
pub fn status()->bool{unsafe{
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let h=crate::install::find();
    if h.is_null(){report("not running");return false;}
    let mut pid=0;GetWindowThreadProcessId(h,&mut pid);
    let mut bits=0usize;
    if SendMessageTimeoutW(h,crate::desktop::HEALTH,0,0,SMTO_ABORTIFHUNG,500,&mut bits)==0{report("no response");return false;}
    report(&format!("menu={} cpu={} gpu={} rows={} temperature_gpu={} watts_cpu={} watts_gpu={} forecast={} offline={} pending={} location_unavailable={}",bits&15,bits&128!=0,bits&256!=0,bits&512!=0,bits&1024!=0,bits&2048!=0,bits&4096!=0,bits&16!=0,bits&32!=0,bits&64!=0,bits&(1usize<<32)!=0));
    report(&format!("sample_second={}",(bits>>16)&0x7fff));
    let shell=crate::strip::tray();let rect=bounds(shell);
    report(&format!("autohide={} taskbar={} top={} bottom={}",
        crate::visibility::auto_hide(),IsWindowVisible(shell),rect.top,rect.bottom));
    let r=bounds(h);let ext=GetWindowLongW(h,GWL_EXSTYLE)as u32;
    let m=FindWindowW(crate::wide(crate::native::PANEL).as_ptr(),std::ptr::null());
    let settings=FindWindowW(crate::wide(crate::native::SETTINGS).as_ptr(),std::ptr::null());
    report(&format!("pid={pid} bar={} x={} y={} w={} h={} layered={} dpi={} fullscreen={} covered={} capture={} drag={} popup={} settings={} responding={}",
        IsWindowVisible(h),r.left,r.top,r.right-r.left,r.bottom-r.top,ext&WS_EX_LAYERED!=0,crate::native::dpi(h),fullscreen(),crate::visibility::covered_by(h,crate::strip::tray()),bits&8192!=0,bits&16384!=0,
        IsWindowVisible(m),IsWindowVisible(settings),IsHungAppWindow(h)==0));
    ext&WS_EX_LAYERED!=0&&IsHungAppWindow(h)==0
}}
fn luminance(rgb:u32)->f64{
    let channel=|i:u32|{let v=((rgb>>i)&255)as f64/255.;if v<=0.04045{v/12.92}else{((v+0.055)/1.055).powf(2.4)}};
    0.2126*channel(16)+0.7152*channel(8)+0.0722*channel(0)
}
fn contrast(a:u32,b:u32)->f64{
    let (a,b)=(luminance(a),luminance(b));(a.max(b)+0.05)/(a.min(b)+0.05)
}
fn draw_scene(s:&Surface,idx:usize,c:&Theme,p:&Prefs,f:&Frame,h:&History,o:&Online,step:usize)->bool{
    use crate::panel::*;
    if idx==COUNT{
        let l=layout(p,Slot{left:0,right:2400,top:0,bottom:px(40,s.dpi),dpi:s.dpi});
        s.begin(0);
        strip(s,c,&l,p,f,h,o,Gesture{hot:if step%4==0{Some(1)}else{None},..Default::default()});
    }else{
        let plan=Plan::new(idx,p,f,o);
        let input=Interaction{span:step/5%4,hot:if step%4==0{Action::Settings}else{Action::None},..Default::default()};
        let mut panel=Panel{s,c,p,f,online:o,hist:h,id:idx,state:&input,rows:&f.processes,hits:vec![],w:width(idx)as f32,height:plan.height as f32,y:0.};
        s.begin(c.bg);panel.paint(&plan);
    }
    s.finish()
}
pub fn benchmark()->bool{
    let (p,mut f,h,o)=fixture(false,false);
    let c=Theme::new(&p,true);
    for id in [COUNT,RAM,CPU]{
        let w=if id==COUNT{463}else{crate::panel::width(id)};
        let height=if id==COUNT{40}else{crate::panel::Plan::new(id,&p,&f,&o).height};
        let Ok(raw)=Surface::new(w,height,96,id==COUNT)else{return false;};
        let Ok(cached)=Surface::new(w,height,96,id==COUNT)else{return false;};
        cached.cache_text(true);
        let mut times=[Vec::new(),Vec::new()];
        for frame in 0..52{
            f.raw.cpu=(frame*17%101)as f64;
            f.raw.ram=(frame%7+4)as f64*1073741824.;
            f.raw.tx=(frame*17542)as f64;f.processes[0].ram+=7340032;
            for k in [frame%2,1-frame%2]{
                let s=if k==0{&raw}else{&cached};
                let start=Instant::now();
                if !draw_scene(s,id,&c,&p,&f,&h,&o,frame){return false;}
                if frame>=2{times[k].push(start.elapsed().as_micros());}
            }
            if raw.pixels()!=cached.pixels(){report(&format!("unstable pixels id={id} frame={frame}"));return false;}
        }
        for t in &mut times{t.sort_unstable();}
        report(&format!("id={id} frames=50 equal=true raw_us={} p95={} cache_us={} p95={}",times[0][25],times[0][47],times[1][25],times[1][47]));
    }
    true
}
pub fn selftest()->bool{
    use crate::panel::*;
    let mut count=0;let mut render=Vec::new();let mut minimum=100f64;
    let version=crate::install::version_field(&crate::install::current(),"ProductVersion");
    if version!=VERSION{report(&format!("unexpected version {version}"));return false;}
    for dark in [true,false]{for en in [false,true]{
        let(mut p,f,h,o)=fixture(en,false);
        for accent in 0..7{
            p[Accent]=accent;let c=Theme::new(&p,dark);
            for foreground in [c.ink,c.muted,c.blue,c.red,c.green,c.amber]{
                minimum=minimum.min(contrast(foreground,c.card));
            }
        }
        p[Accent]=5;
        let c=Theme::new(&p,dark);
        for dpi in [96,120,144,192]{
            let l=layout(&p,Slot{left:0,right:2400,top:0,bottom:px(40,dpi),dpi});
            let Ok(s)=Surface::new(l.width,l.slot.height(),dpi,true)else{return false;};
            s.begin(0);strip(&s,&c,&l,&p,&f,&h,&o,Gesture::default());
            if !s.finish()||s.pixels()[3]>1||!s.pixels().iter().skip(3).step_by(4).any(|a|*a>210){report("bar alpha failed");return false;}
            for id in [COUNT,CPU,RAM,GPU,NET,DISK]{
                let w=if id==COUNT{l.width}else{px(width(id),dpi)};
                let height=if id==COUNT{l.slot.height()}else{px(Plan::new(id,&p,&f,&o).height,dpi)};
                let Ok(surface)=Surface::new(w,height,dpi,id==COUNT)else{return false;};
                if !draw_scene(&surface,id,&c,&p,&f,&h,&o,0){return false;}
                let expected=surface.pixels().to_vec();
                surface.cache_text(true);
                for frame in [1,0]{
                    if !draw_scene(&surface,id,&c,&p,&f,&h,&o,frame){return false;}
                }
                if surface.pixels()!=expected{report(&format!("cached redraw differs id={id} dpi={dpi}"));return false;}
            }
            for empty in [true,false]{
                let(p,f,h,o)=fixture(en,empty);
                for id in 0..COUNT{
                    let plan=Plan::new(id,&p,&f,&o);let width=width(id);let height=plan.height.min(810);
                    let Ok(s)=Surface::new(px(width,dpi),px(height,dpi),dpi,false)else{report("surface failed");return false;};
                    let state=Interaction{span:count%4,hot:Action::Settings,focus:Action::Toggle,..Default::default()};
                    let start=Instant::now();
                    s.begin(c.bg);
                    let mut menu=Panel{s:&s,c:&c,p:&p,f:&f,online:&o,hist:&h,id,state:&state,rows:&f.processes,hits:vec![],w:width as f32,height:height as f32,y:0.};
                    menu.paint(&plan);
                    if !s.finish(){report("end draw failed");return false;}
                    render.push(start.elapsed().as_micros());
                    let targets=&menu.hits;
                    if targets.iter().filter(|hit|hit.action==Action::Settings).count()!=1{report(&format!("settings target count failed id={id}"));return false;}
                    if targets.iter().any(|b|b.x<0.||b.y<0.||b.x+b.w>width as f32||b.y+b.h>plan.height as f32){report(&format!("hit out of bounds id={id}"));return false;}
                    count+=1;
                }
            }
        }
    }}
    render.sort_unstable();
    report(&format!("version={VERSION} panels={count} min_contrast={minimum:.2}:1 dpi=96,120,144,192 alpha=ok render_us p50={} p95={} max={}",render[count/2],render[count*95/100],render[count-1]));
    if minimum<4.5{return false;}
    crate::settings::verify()
}
#[cfg(test)]
mod contrast_tests{
    use super::*;
    #[test]fn readable(){
        for dark in [true,false]{for accent in 0..7{
            let mut p=Prefs::default();p[Accent]=accent;let c=Theme::new(&p,dark);
            for ink in [c.ink,c.muted,c.blue,c.green,c.amber,c.red]{
                assert!(contrast(ink,c.card)>=4.5,"ink={ink:06x} ratio={}",contrast(ink,c.card));
            }
            assert!(contrast(c.positive,c.selected)>=4.5);
        }}
    }
}
