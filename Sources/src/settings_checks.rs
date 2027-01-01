// Tars - Tests des contrôles Windows et des enregistrements successifs - 01/01/2027 - Nicolas Richard
pub fn check_open()->bool{unsafe{
    let before=registry(APP_KEY,"Options");
    let p=Prefs::default();
    let h=show(null_mut(),p,vec![],0,Some((96,MIN_W)));
    if h.is_null(){return false;}
    // Keep this test window off the desktop and out of the task switcher.
    SetWindowLongW(h,GWL_EXSTYLE,GetWindowLongW(h,GWL_EXSTYLE)|WS_EX_TOOLWINDOW as i32|WS_EX_NOACTIVATE as i32);
    let ok=SetWindowPos(h,null_mut(),-30000,-30000,0,0,SWP_NOSIZE|SWP_NOZORDER|SWP_NOACTIVATE)!=0
        &&IsWindowVisible(h)==0&&reveal(h)&&IsWindowVisible(h)!=0
        &&window()==h&&GetForegroundWindow()!=h&&GetCapture()!=h;
    DestroyWindow(h);
    let confirm=show(null_mut(),p,vec![],0,Some((96,MIN_W)));
    if confirm.is_null(){return false;}
    command(confirm,CONFIRM as usize);
    let passed=ok&&window().is_null()&&before==registry(APP_KEY,"Options");
    crate::checks::report(&format!("settings_first_open={passed}"));
    passed
}}
pub fn verify()->bool{
    use crate::checks::report;
    let before=registry(APP_KEY,"Options");
    let mut cases=0;let mut resize=Vec::new();
    for (dpi,w) in [(96,MIN_W),(120,790),(144,MIN_W),(192,820)]{
        for dark in [false,true]{
            let mut p=Prefs::default();p[Appearance]=if dark{2}else{1};
            let h=show(null_mut(),p,vec![(2,"Principal (C:)".into()),(25,"Test (Z:)".into())],0,Some((dpi,w)));
            if h.is_null(){report("settings creation failed");return false;}
            let controls_ok=|d:&mut Dialog|{
                let mut version=false;
                for child in &d.controls{
                    if child.win.is_null(){return false;}
                    let r=child.pos;
                    if r.x<0||r.y<0||r.x+r.w>d.width||r.y+r.h>d.height&&!matches!(child.kind,Kind::Choice(_)){
                        report(&format!("bounds page={} ctrl={} at {}+{},{}+{}",d.page,child.id,r.x,r.w,r.y,r.h));return false;
                    }
                    if matches!(child.kind,Kind::Hint)&&text(child.win)==format!("Version {VERSION}"){version=true;}
                    if let Kind::Choice(c)=&child.kind{
                        let i=wnd(child.win,CB_GETCURSEL,0,0)as usize;
                        if c.values.get(i)!=Some(&d.draft[c.key]){report(&format!("combo {:?}",c.key));return false;}
                    }
                }
                version
            };
            for lang in [1,0]{
                let Some(id)=change(|d|d.controls.iter().find(|c|matches!(&c.kind,Kind::Choice(v) if v.key==Language)).map(|c|c.id))else{return false;};
                wnd(ctrl(h,id),CB_SETCURSEL,lang,0);
                refresh(0,id);
                if change(|d|d.draft[Language])!=lang as i32{return false;}
                for page in 0..=ABOUT{
                    refresh(page,NAV);
                    if !change(controls_ok){report(&format!("settings failed page={page} dpi={dpi}"));return false;}
                    if page==1{
                        let list=ctrl(h,ITEMS);
                        let ok=change(|d|{
                            let (w,h)=(d.width,d.height);
                            for step in (0..=12).chain((0..12).rev()){
                                let start=std::time::Instant::now();
                                if !d.resize(w+step*8,h+step*4){return false;}
                                resize.push(start.elapsed().as_micros());
                            }
                            d.width==w&&d.height==h&&controls_ok(d)
                        });
                        if !ok||ctrl(h,ITEMS)!=list{report("resize changed controls");return false;}
                        unsafe{
                            let mut a=RECT::default();let mut b=RECT::default();
                            wnd(list,LVM_GETITEMRECT,0,&mut a as *mut _ as isize);
                            wnd(list,LVM_GETITEMRECT,2,&mut b as *mut _ as isize);
                            let point=|r:RECT|((r.top+r.bottom)/2*65536+px(53,dpi))as isize;
                            wnd(list,WM_LBUTTONDOWN,1,point(a));
                            wnd(list,WM_MOUSEMOVE,1,point(b));
                            if !REORDER.with(|r|r.get()==Some((0,2))){report("missing insert marker");return false;}
                            wnd(list,WM_CANCELMODE,0,0);
                            if !GetCapture().is_null()||REORDER.with(|r|r.get().is_some()){return false;}
                        }
                        wnd(h,DROP_ROW,0,2);
                        if !change(|d|d.draft.order[2]==CPU){report("drag failed");return false;}
                        wnd(h,DROP_ROW,2,0);
                        if !change(|d|d.draft.order==p.order){return false;}
                        command(h,DOWN as usize);
                        if !change(|d|d.draft.order[0]==RAM&&d.draft.order[1]==CPU){report("move down failed");return false;}
                        command(h,UP as usize);
                        if !change(|d|d.draft.order==p.order){report("move up failed");return false;}
                    }
                    let control=ctrl(h,NAV);
                    let snapshot=change(|d|{d.collect();Some((d.draft,d.login,d.selected))}).unwrap();
                    wnd(h,WM_COMMAND,IDOK as usize,0);
                    if window()!=h||ctrl(h,NAV)!=control||!change(|d|d.page==page&&(d.saved,d.saved_login,d.selected)==snapshot){
                        report("save lost the active settings page");return false;
                    }
                    cases+=1;
                }
                refresh(0,NAV);
            }
            refresh(6,NAV);
            if ctrl(h,RULE_NEW).is_null()||!ctrl(h,RULE_SAVE).is_null(){return false;}
            let source=ctrl(h,RULE_PRESET);
            let area=ctrl(h,RULE_DROP);
            if source.is_null()||area.is_null(){return false;}
            unsafe{
                let mut pt=POINT{x:12,y:12};ClientToScreen(area,&mut pt);ScreenToClient(source,&mut pt);
                let dest=(pt.x as u16 as usize|((pt.y as u16 as usize)<<16))as isize;
                wnd(source,WM_LBUTTONDOWN,1,0x00090009);
                wnd(source,WM_MOUSEMOVE,1,dest);
                wnd(source,WM_LBUTTONUP,0,dest);
                let mut msg=MSG::default();
                if PeekMessageW(&mut msg,h,DROP_RULE,DROP_RULE,PM_REMOVE)==0{return false;}
                DispatchMessageW(&msg);
                if !GetCapture().is_null()||!change(|d|d.draft.rules[0].metric==1){return false;}
            }
            command(h,RULE_FIRST as usize);command(h,RULE_REMOVE as usize);
            command(h,RULE_PRESET as usize);
            if !change(|d|d.editing&&d.draft[Duration]==60){return false;}
            command(h,RULE_SAVE as usize);
            if ctrl(h,RULE_FIRST).is_null(){return false;}
            if !change(|d|d.draft.rules[0].valid()&&d.draft.on(AlertCpu)){return false;}
            command(h,RULE_NEW as usize);
            change(|d|{d.draft[Threshold]=77;d.render();});
            command(h,RULE_SAVE as usize);
            if !change(|d|d.draft.rules[0].level==77&&d.draft.rules[1].level==90){return false;}
            wnd(h,DROP_RULE,RULE_FIRST as usize,(RULE_FIRST+1)as isize);
            if !change(|d|d.draft.rules[0].level==90){return false;}
            command(h,RULE_FIRST as usize);
            command(h,RULE_REMOVE as usize);
            if !change(|d|!d.draft.rules[1].valid()&&d.draft.rules[0].level==77&&d.draft.on(AlertCpu)){return false;}
            wnd(h,DROP_RULE,RULE_FIRST as usize,BIN as isize);
            if change(|d|d.draft.rules.iter().any(|r|r.valid())||d.draft.on(AlertCpu)){return false;}
            refresh(8,NAV);
            for city in ["Paris","Tokyo","Oslo","Lisbonne","Vienne"]{
                unsafe{SetWindowTextW(ctrl(h,CITY_EDIT),wide(city).as_ptr());}
                command(h,CITY_ADD as usize);
            }
            if !change(controls_ok)||!ctrl(h,CITY_EDIT).is_null(){return false;}
            command(h,(CITY_FIRST+1)as usize);
            wnd(h,DROP_CITY,1,0);
            if !change(|d|d.draft.city()==Some("Tokyo")&&d.draft[CityIndex]==1){return false;}
            command(h,CITY_REMOVE as usize);
            if !change(|d|d.draft.city().is_none()&&d.draft.places().count()==4){return false;}
            let Some(manual)=change(|d|d.controls.iter().find(|c|matches!(c.kind,Kind::Check(Manual))).map(|c|c.id))else{return false;};
            for enabled in [false,true,false]{
                wnd(ctrl(h,manual),BM_SETCHECK,enabled as usize,0);
                command(h,manual as usize);
                if !change(|d|d.controls.iter().filter(|c|matches!(c.kind,Kind::Coordinate(..))).all(|c|unsafe{(IsWindowEnabled(c.win)!=0)==enabled})){return false;}
            }
            refresh(0,NAV);
            let start=ctrl(h,STARTUP);
            let first=change(|d|d.saved_login);
            for expected in [!first,first]{
                wnd(start,BM_SETCHECK,expected as usize,0);
                command(h,IDOK as usize);
                if !text(ctrl(h,IDOK)).starts_with('✓')||window()!=h||ctrl(h,STARTUP)!=start||!change(|d|d.saved_login==expected&&d.login==expected){
                    report("consecutive saves failed");return false;
                }
            }
            wnd(start,BM_SETCHECK,(!first)as usize,0);
            if change(|d|d.saved_login)!=first{report("unsaved change modified saved settings");return false;}
            command(h,IDCANCEL as usize);
            if !window().is_null()||before!=registry(APP_KEY,"Options"){report("cancel wrote preferences");return false;}
        }
    }
    resize.sort_unstable();report(&format!("resize={} preserved=true p95_us={} max_us={}",resize.len(),resize[resize.len()*95/100],resize.last().unwrap()));
    report(&format!("settings={cases} modes=FR+EN themes=light+dark controls=ok order=ok save_keep_open=ok save_twice=ok cancel=ok"));
    true
}
