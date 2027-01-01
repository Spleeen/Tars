// Tars - Commande Réglages native et accessible - 29/12/2026 - Nicolas Richard
const GEAR:usize=407;
unsafe extern "system" fn gear_proc(h:HWND,msg:u32,w:usize,l:isize,_:usize,_:usize)->isize{
    match msg{
        WM_MOUSEMOVE=>{
            watch(h);
            access(|a|{
                if a.focus.hot!=Action::Settings{
                    a.focus.hot=Action::Settings;a.focus.pointer=None;a.paint_popup();
                }
            });
        }
        MOUSE_LEAVE=>access(|a|{
            if a.focus.hot==Action::Settings{a.focus.hot=Action::None;a.paint_popup();}
        }),
        WM_LBUTTONDOWN=>access(|a|{
            a.focus.down=Action::Settings;a.paint_popup();
        }),
        WM_CANCELMODE|WM_CAPTURECHANGED|WM_LBUTTONUP=>access(|a|{
            if a.focus.down==Action::Settings{a.focus.down=Action::None;a.paint_popup();}
        }),
        WM_SETFOCUS=>access(|a|{
            if !key(VK_LBUTTON){a.focus.focus=Action::Settings;a.paint_popup();}
        }),
        WM_SETCURSOR=>{cursor(true);return 1;}
        WM_KEYDOWN if w as u16!=VK_SPACE=>{
            access(|a|{
                a.focus.focus=Action::Settings;
                a.keyboard(w as u16);
                if a.menu<COUNT&&a.focus.focus!=Action::Settings{SetFocus(a.popup);}
            });
            return 0;
        }
        _=>{}
    }
    windows_sys::Win32::UI::Shell::DefSubclassProc(h,msg,w,l)
}
fn make_gear(panel:HWND,p:&Prefs)->HWND{unsafe{
    let h=CreateWindowExW(0,wide("Button").as_ptr(),wide(p.t("Réglages","Settings")).as_ptr(),
        WS_VISIBLE|WS_CHILD|WS_TABSTOP|BS_OWNERDRAW as u32,0,0,1,1,panel,GEAR as HMENU,instance(),null());
    if !h.is_null(){windows_sys::Win32::UI::Shell::SetWindowSubclass(h,Some(gear_proc),GEAR,0);}
    h
}}
impl App{
    fn position_gear(&mut self,w:i32,h:i32,dpi:u32){
        if self.gear.is_null(){return;}
        let x=px(w-40,dpi);let y=px(h-FOOT+5,dpi);
        let edge=px(32,dpi);
        if self.button_pos!=(x,y,edge){
            self.button_pos=(x,y,edge);
            unsafe{SetWindowPos(self.gear,null_mut(),x,y,edge,edge,SWP_NOACTIVATE|SWP_NOZORDER|SWP_NOREDRAW);}
            let area=RECT{left:0,top:0,right:edge,bottom:edge};
            if self.prefs.on(Tooltips){self.gear_tip.set(self.gear,area,&Action::Settings.tip(&self.prefs),self.palette.dark);}else{self.gear_tip.hide();}
        }
        redraw(self.gear);
    }
}
