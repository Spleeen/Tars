// Tars - Essai Windows des gestes dans une fenêtre cachée - 01/01/2027 - Nicolas Richard
pub fn test_tiles() -> bool {
    unsafe {
        let class = "NR.Tars.TileCheck";
        if !register(class, Some(panel_proc), 0) { return false; }
        let popup = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            wide(class).as_ptr(), null(), WS_POPUP | WS_CLIPCHILDREN,
            0, 0, 0, 0, null_mut(), null_mut(), instance(), null(),
        );
        if popup.is_null() { return false; }
        let before = (registry(APP_KEY, "Options"), registry(APP_KEY, "PanelOptions"));
        let test = || -> bool {
            let (mut prefs, frame, history, online) = crate::checks::fixture(false, false);
            prefs[Tooltips] = 0;
            prefs[Appearance] = 3;
            let Some(mut app) = App::new(popup, popup, prefs) else { return false };
            app.frame = frame;
            app.history = history;
            app.online = online;
            app.menu = GPU;
            app.layout.slot.dpi = dpi(popup);
            app.anchor = POINT { x: 500, y: 1200 };
            app.paint_popup();
            let scale = app.layout.slot.dpi;
            let Some((_, second)) = app.focus.targets.get(1).copied() else { return false };
            let Some(((_, end), _)) = app.focus.targets.get(1).copied() else { return false };
            let at = |x, y| (px(x, scale) | (px(y, scale) << 16)) as isize;
            let top = at(84, 56);
            let dest = at(90, end as i32 - 24);
            let mut opacity = 0;
            if GetLayeredWindowAttributes(popup, null_mut(), &mut opacity, null_mut()) == 0
                || opacity < 228 { return false; }
            app.prefs[Appearance] = 2;
            app.paint_popup();
            if GetLayeredWindowAttributes(popup, null_mut(), &mut opacity, null_mut()) == 0
                || opacity != 255 { return false; }
            APP.with(|state| state.replace(Some(app)));
            for cancel in [WM_CANCELMODE, WM_KEYDOWN, WM_LBUTTONUP] {
                SendMessageW(popup, WM_LBUTTONDOWN, 1, top);
                SendMessageW(popup, WM_MOUSEMOVE, 1, dest);
                if GetCapture() != popup || !access(|a| a.focus.lift.is_some_and(
                    |d| d.active && d.dest == Some(second) && d.top > 100.
                )) { return false; }
                SendMessageW(popup, cancel, VK_ESCAPE as usize, at(2, 20));
                if !GetCapture().is_null() || access(|a| a.focus.lift.is_some()) {
                    return false;
                }
            }
            IsWindowVisible(popup) == 0 && GetForegroundWindow() != popup &&
                before == (registry(APP_KEY, "Options"), registry(APP_KEY, "PanelOptions"))
        };
        let ok = test();
        if GetCapture() == popup { ReleaseCapture(); }
        APP.with(|state| state.take());
        DestroyWindow(popup);
        crate::checks::report(&format!("tiles_native_messages={ok}"));
        ok
    }
}
