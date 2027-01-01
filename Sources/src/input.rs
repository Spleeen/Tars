// Tars - Déplacement, menus et clavier - 01/01/2027 - Nicolas Richard
impl App{
    fn hover_bar(&mut self,point:POINT){
        let Some(mut drag)=self.drag else{
            let next=self.layout.hit(point.x);
            if next==self.gesture.hot{return;}
            self.gesture.hot=next;
            if let Some(i)=next.filter(|_|self.prefs.on(Tooltips)){
                let b=&self.layout.cells[i];let slot=self.layout.slot;
                let desc=graphs::description(&self.prefs,&self.frame,&self.online,b.id);
                self.tooltip.set(self.bar,RECT{left:px(b.x,slot.dpi),right:px(b.x+b.w,slot.dpi),top:0,bottom:slot.height()},&desc,self.style.dark);
            }else{self.tooltip.hide();}
            self.paint_bar();return;
        };
        let screen=pointer().x;
        let threshold=unsafe{windows_sys::Win32::UI::HiDpi::GetSystemMetricsForDpi(SM_CXDRAG,self.layout.slot.dpi)}.max(3);
        let before=(drag.moving,drag.next,drag.to);
        strip::drag(&mut drag,&self.layout,screen,threshold);
        if unsafe{GetAsyncKeyState(VK_LBUTTON as i32)}>=0{self.cancel_drag();return;}
        if !drag.moving{return;}
        if !before.0{
            unsafe{SetCapture(self.bar);if GetCapture()!=self.bar{self.cancel_drag();return;}}
            timer(self.bar,CHECK_DRAG,80);
        }
        if self.force_move{
            drag.to=None;drag.next=self.layout.slot.limit(self.layout.width,drag.x+screen-drag.start);
        }
        self.gesture.hot=None;self.gesture.target=drag.to;
        self.gesture.slide=drag.to.map(|_|screen-drag.start);
        self.drag=Some(drag);
        unsafe{SetCursor(LoadCursorW(null_mut(),IDC_HAND));}
        if before.0&&before.2.is_none()&&drag.to.is_none(){
            if drag.next!=before.1{unsafe{SetWindowPos(self.bar,null_mut(),drag.next,self.layout.slot.top,0,0,SWP_NOSIZE|SWP_NOZORDER|SWP_NOACTIVATE);}}
        }else if drag.to.is_some()||(drag.moving,drag.next,drag.to)!=before{self.paint_bar();}
    }
    fn begin_drag(&mut self,point:POINT){
        let Some(index)=self.layout.hit(point.x)else{return;};
        let screen=pointer().x;
        self.tooltip.hide();
        self.gesture.down=Some(index);
        self.drag=Some(Drag{index,start:screen,x:self.layout.x,next:self.layout.x,..Default::default()});
        self.force_move=key(VK_SHIFT);
        watch(self.bar);
        self.paint_bar();
    }
    fn cancel_drag(&mut self){
        if self.drag.take().is_none(){return;}
        stop_timer(self.bar,CHECK_DRAG);
        unsafe{if GetCapture()==self.bar{ReleaseCapture();}}
        self.gesture=Gesture::default();self.force_move=false;
        if self.arrange_due{self.reflow();}
        self.paint_bar();
    }
    fn release_bar(&mut self,point:POINT){
        let Some(drag)=self.drag else{return;};
        self.cancel_drag();
        if drag.moving{
            self.close();
            let mut saved=Prefs::load();strip::drop_item(&mut saved,&self.layout,&drag);
            if saved!=self.prefs{
                if saved.save(){
                    self.prefs=saved;self.set_slot(self.layout.slot);
                    settings::synchronize_bar(saved);
                }else{error(&self.prefs,"Impossible de mémoriser la position.","Couldn’t save the position.");}
            }
        }else if self.layout.hit(point.x)==Some(drag.index)&&point.y>=0&&point.y<self.layout.slot.height(){
            let id=self.layout.cells[drag.index].id;
            if id==self.menu{self.close();}
            else{self.pop(id,self.layout.anchor(id),true);}
        }
    }
    fn at(&self,point:POINT)->(f32,f32){
        let scale=self.page.as_ref().map(|s|s.scale).unwrap_or(1.);
        (point.x as f32/scale,point.y as f32/scale)
    }
    fn hit(&self,x:f32,y:f32)->Action{
        if self.page.as_ref().is_some_and(|s|y>=s.height as f32/s.scale-FOOT as f32){
            return self.hits.iter().rev().filter(|h|matches!(h.action,Action::Settings|Action::Span(_)|Action::Pin|Action::Toggle|Action::EditTiles|Action::Restore|Action::NextCity))
                .find(|h|h.contains(x,y)).map(|h|h.action).unwrap_or_default();
        }
        match action_at(&self.hits,x,y){Action::Tile(_)=>Action::None,a=>a}
    }
    fn cancel_lift(&mut self){
        stop_timer(self.popup,CHECK_DRAG);
        self.focus.lift=None;self.focus.down=Action::None;self.focus.hot=Action::None;
        self.focus.tile=None;self.action_tip.hide();
        unsafe{if GetCapture()==self.popup{ReleaseCapture();}}
    }
    fn press_tile(&mut self,point:POINT){
        let(x,y)=self.at(point);
        self.action_tip.hide();self.focus.down=self.hit(x,y);self.focus.focus=Action::None;
        let bottom=self.page.as_ref().map_or(0.,|s|s.height as f32/s.scale-FOOT as f32);
        if !matches!(self.focus.down,Action::Remove(_))&&x>=8.&&x<width(self.menu)as f32-8.&&y<bottom{
            if let Some(&((top,_),src))=self.focus.targets.iter().find(|((a,b),_)|y>=*a&&y<*b){
                self.focus.lift=Some(Lift{src,start:(x,y),offset:y-top,top,active:false,dest:None});
                unsafe{SetCapture(self.popup);if GetCapture()!=self.popup{self.cancel_lift();}else{timer(self.popup,CHECK_DRAG,120);}}
            }
        }
        self.paint_popup();
    }
    fn update_lift(&mut self,x:f32,y:f32){
        let Some(d)=self.focus.lift.as_mut()else{return};
        let Some(s)=self.page.as_ref()else{return};
        let threshold=|k|unsafe{windows_sys::Win32::UI::HiDpi::GetSystemMetricsForDpi(k,s.dpi).max(3)as f32/s.scale};
        d.update((x,y),(threshold(SM_CXDRAG),threshold(SM_CYDRAG)),&self.focus.targets,
            width(self.menu)as f32,s.height as f32/s.scale-FOOT as f32);
    }
    fn move_mouse(&mut self,point:POINT){
        let (x,y)=self.at(point);
        self.update_lift(x,y);
        if self.focus.lift.is_some_and(|d|d.active){
            self.focus.hot=Action::None;self.focus.down=Action::None;self.focus.pointer=None;
            cursor(true);self.action_tip.hide();self.paint_popup();return;
        }
        let action=self.hit(x,y);
        let change=action!=self.focus.hot;
        let graph_width=width(self.menu)as f32-80.;
        let over=if self.prefs.on(Tooltips)&&action==Action::None&&x>=60.&&x<=60.+graph_width{
            self.plots.iter().find(|&&(a,b)|y>=a as f32&&y<=b as f32).map(|&(a,_)|{
                let step=(graph_width/DURATIONS[self.focus.span]as f32).max(1.);
                (60.+((x-60.)/step).round()*step,a as f32+1.)
            })
        }else{None};
        let inspect=self.focus.pointer!=over;
        self.focus.pointer=over;self.focus.hot=action;
        cursor(action!=Action::None||self.hits.iter().any(|h|matches!(h.action,Action::Tile(_))&&h.contains(x,y)));
        if change{
            self.action_tip.hide();
            if let Some(hit)=self.hits.iter().find(|h|self.prefs.on(Tooltips)&&h.action==action){
                let scale=self.page.as_ref().map(|s|s.scale).unwrap_or(1.);
                let area=RECT{left:(hit.x*scale)as i32,top:(hit.y*scale)as i32,right:((hit.x+hit.w)*scale)as i32,bottom:((hit.y+hit.h)*scale)as i32};
                let tip=if action==Action::Toggle{
                    if self.prefs.has(self.menu){self.prefs.t("Masquer cet indicateur dans la barre","Hide this taskbar indicator")}
                    else{self.prefs.t("Afficher cet indicateur dans la barre","Show this taskbar indicator")}.to_owned()
                }else{action.tip(&self.prefs)};
                self.action_tip.set(self.popup,area,&tip,self.palette.dark);
            }
        }
        if change||inspect{self.paint_popup();}
    }
    fn scroll(&mut self,delta:i32){
        let value=self.focus.scroll.saturating_add(delta).clamp(0,self.max_scroll);
        if value==self.focus.scroll{return;}
        self.focus.scroll=value;self.focus.pointer=None;self.focus.hot=Action::None;
        self.focus.down=Action::None;self.action_tip.hide();self.paint_popup();
    }
    fn keyboard(&mut self,keycode:u16){
        match keycode{
            VK_ESCAPE if self.focus.tile.is_some()||self.focus.lift.is_some()=>{self.cancel_lift();self.paint_popup();}
            _ if self.focus.lift.is_some()=>return,
            VK_ESCAPE=>self.close(),
            VK_PRIOR=>self.scroll(-180),VK_NEXT=>self.scroll(180),
            VK_HOME=>self.scroll(-99999),VK_END=>self.scroll(99999),
            VK_F1=>self.action(Action::Settings),
            VK_OEM_COMMA if key(VK_CONTROL)=>self.action(Action::Settings),
            VK_RETURN|VK_SPACE if self.focus.focus!=Action::None=>self.action(self.focus.focus),
            VK_TAB|VK_UP|VK_DOWN=>{
                if self.hits.is_empty(){return;}
                let backwards=keycode==VK_UP||keycode==VK_TAB&&key(VK_SHIFT);
                let idx=self.hits.iter().position(|v|v.action==self.focus.focus);
                let count=self.hits.len();
                let next=if backwards{(idx.unwrap_or(0)+count-1)%count}else{idx.map(|i|(i+1)%count).unwrap_or(0)};
                let hit=self.hits[next];self.focus.focus=hit.action;
                if !self.gear.is_null(){unsafe{SetFocus(if hit.action==Action::Settings{self.gear}else{self.popup});}}
                self.focus.hot=Action::None;self.focus.pointer=None;self.action_tip.hide();
                if let Some(s)=self.page.as_ref(){
                    let bottom=s.height as f32/s.scale-FOOT as f32;
                    if hit.y<0.{self.scroll(hit.y.floor()as i32-4);}
                    else if hit.y<bottom&&hit.y+hit.h>bottom{self.scroll((hit.y+hit.h-bottom).ceil()as i32+4);}
                }
                self.paint_popup();
            }
            VK_LEFT|VK_RIGHT=>{
                let mut ids:Vec<usize>=self.prefs.order.into_iter().filter(|&id|self.prefs.has(id)).collect();
                if ids.len()<=1{ids=(0..COUNT).collect();}
                let i=ids.iter().position(|&id|id==self.menu).unwrap_or(0);
                let id=ids[(i+if keycode==VK_LEFT{ids.len()-1}else{1})%ids.len()];
                self.pop(id,self.layout.anchor(id),true);
            }
            _=>{}
        }
    }
    fn action(&mut self,a:Action){
        self.focus.down=Action::None;
        if a==Action::None{self.paint_popup();return;}
        match a{
            Action::Go(id)=>self.pop(id,self.anchor,true),
            Action::LocationSettings=>{self.close();open(self.bar,"ms-settings:privacy-location");}
            Action::EditTiles=>{self.focus.editing=!self.focus.editing;self.paint_popup();}
            Action::Remove(_)|Action::Restore=>{
                let mut p=self.prefs;
                if let Action::Remove(k)=a{
                    if !self.focus.editing||self.focus.targets.len()<2||!self.focus.targets.iter().any(|t|t.1==k){return;}
                    p.remove(self.menu,k);
                }else{p.restore_tiles(self.menu);}
                if p.save(){self.prefs=p;settings::synchronize_bar(p);}
                self.focus.hot=Action::None;self.focus.focus=Action::None;self.focus.tile=None;self.paint_popup();
            }
            Action::NextCity=>{
                let mut p=self.prefs;let n=p.places().count()as i32;
                p[CityIndex]=(p[CityIndex]+1)%(n+1);
                if p.save(){
                    self.prefs=p;settings::synchronize_bar(p);self.generation+=1;self.online.network_changed();
                    self.focus.scroll=0;self.fetch(false);self.paint_popup();self.paint_bar();
                }
            }
            Action::Toggle=>{
                let mut p=self.prefs;p[Visible]^=1<<self.menu;
                if p[Visible]==0{self.action(Action::Configure(1));return;}
                if p.save(){self.prefs=p;self.set_slot(self.layout.slot);settings::synchronize_bar(p);self.paint_popup();}
            }
            Action::Tile(id)=>{
                if let Some(old)=self.focus.tile.take(){
                    let mut p=self.prefs;p.move_tile(self.menu,old,id);
                    if p.save(){self.prefs=p;settings::synchronize_bar(p);}
                }else{self.focus.tile=Some(id);}
                self.paint_popup();
            }
            Action::Span(i)=>{self.focus.span=i.min(3);self.paint_popup();}
            Action::Month(delta)=>{self.focus.month=(self.focus.month+delta).clamp(-1200,1200);self.paint_popup();}
            Action::ResetMonth=>{self.focus.month=0;self.paint_popup();}
            Action::Pin=>{self.focus.pinned=!self.focus.pinned;self.paint_popup();}
            Action::Settings|Action::Configure(_)|Action::About=>{
                let page=match a{Action::Configure(n)=>n,Action::About=>settings::ABOUT,_=>match self.menu{
                    CPU=>2,RAM=>settings::MEMORY_PAGE,GPU=>3,NET=>4,DISK=>5,SENSOR|POWER=>7,
                    WEATHER|ASTRO=>8,ALL=>settings::HELP,_=>0}};
                self.close();
                send(self.bar,OPEN,page,0);
            }
            Action::Quit=>send(self.bar,WM_CLOSE,0,0),
            Action::Manager=>{self.close();tasks(self.bar);}
            Action::Network|Action::Power|Action::Clock|Action::Storage|Action::Drive(_)=>{
                let url=match a{
                    Action::Drive(i) if i<26=>format!("{}:\\",(65+i as u8)as char),
                    Action::Power=>"ms-settings:powersleep".into(),Action::Clock=>"ms-settings:dateandtime".into(),
                    Action::Storage=>"ms-settings:storagesense".into(),_=>"ms-settings:network".into()
                };
                self.close();open(self.bar,&url);
            }
            Action::Local|Action::Public=>{
                let addr=if a==Action::Local{&self.frame.ip}else{&self.online.address};
                if !self.prefs.on(Privacy)&&copy_ip(self.popup,addr){self.focus.copied=a;timer(self.bar,COPIED,1500);self.paint_popup();}
            }
            Action::ResetPosition=>{
                let mut p=self.prefs;p[Offset]=0;
                if p.save(){self.prefs=p;self.set_slot(self.layout.slot);settings::synchronize_bar(p);}
            }
            Action::None=>self.paint_popup(),
        }
    }
}
fn context(h:HWND){
    let Some((p,point))=access(|a|{
        a.close();a.tooltip.hide();
        Some((a.prefs,pointer()))
    })else{return;};
    unsafe{
        let menu=CreatePopupMenu();if menu.is_null(){return;}
        for id in p.order{if id==CLOCK{continue;}
            let flags=MF_STRING|if p.has(id){MF_CHECKED}else{0};
            AppendMenuW(menu,flags,id+1,wide(p.name(id)).as_ptr());
        }
        let cmds=[Action::Manager,Action::Storage,Action::ResetPosition,Action::Settings,Action::About,Action::Quit];
        for(i,a)in cmds.iter().enumerate(){
            if matches!(i,0|3|5){AppendMenuW(menu,MF_SEPARATOR,0,null());}
            AppendMenuW(menu,MF_STRING,i+100,wide(&a.tip(&p)).as_ptr());
        }
        SetForegroundWindow(h);
        let n=TrackPopupMenu(menu,TPM_RETURNCMD|TPM_RIGHTBUTTON|TPM_BOTTOMALIGN|TPM_WORKAREA,point.x,point.y,0,h,null())as usize;
        DestroyMenu(menu);PostMessageW(h,WM_NULL,0,0);
        if (1..=COUNT).contains(&n){access(|a|a.pop(n-1,point,true));}
        else if n>=100{if let Some(&cmd)=cmds.get(n-100){access(|a|a.action(cmd));}}
    }
}
