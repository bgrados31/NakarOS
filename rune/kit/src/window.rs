//! The window without a frame of the system: its background, its edges, its three buttons, the line that says how something went, and how it is started.
use crate::{Kit, Own, parts::*, pictures::Pictures, theme::{self, Theme}, words::say};
use rune::{AppHandle, AppSpec, CloseResponse, Color, El, ResizeEdge, SurfaceFit, Transition, Tx, WindowOptions, el, row, text};

/// The background of every window, with what goes on it.
pub fn ground<S: 'static>(s: &Kit<S>) -> El {
    el().key("window").w_full().h_full().fill(s.theme.nav)
        .child(el().key("nacre").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).pixels_fit(&s.theme.nacre, SurfaceFit::Stretch))
}
/// The place of what floats below, in the middle of what is left of the window from `left`.
pub fn below(key: &str, left: f32) -> El { row().key(key.to_owned()).pin(Some(left), None, Some(RIM), Some(RIM)).justify_center() }
/// How something went.
pub fn toast<S: 'static>(s: &Kit<S>, left: f32) -> Option<El> {
    let (what, bad) = s.toast.as_ref()?;
    let t = &s.theme;
    Some(below("toast-place", left).child(glass(t, 22.0, 0.9).key("toast").role("status").label(what.clone()).transition(Transition::offset(0.0, 14.0)).child(
        row().h(44.0).px(18.0).center_y().child(text(what.clone()).font(font(13.0, 600.0)).color(if *bad { t.danger } else { t.text })))))
}
/// Smaller, bigger and close. `close` may say no.
pub fn buttons<S: Own>(s: &S, max: bool, close: impl Fn(&mut S, &mut Tx) + 'static) -> El {
    row().key("window-buttons").h(44.0).px(4.0).center_y().radius(22.0).fill(s.theme.glass()).shadow(3.0, 14.0, Color::BLACK.alpha(0.08))
        .child(Button::sign("min", say("Minimize")).go(s, "min", |_, tx| tx.minimize()))
        .child(Button::sign(if max { "unmax" } else { "max" }, say("Maximize")).go(s, "max", |_, tx| tx.toggle_maximized()))
        .child(Button::sign("close", say("Close")).go(s, "close", close))
}
/// The window is made bigger from its own edges.
pub fn edges(root: El) -> El {
    const E: f32 = 5.0;
    const C: f32 = 12.0;
    let z = Some(0.0);
    let (c, e) = (Some(C), |k: &str| el().key(k.to_owned()));
    root.child(e("n").pin(c, z, c, None).h(E).window_resize(ResizeEdge::North)).child(e("s").pin(c, None, c, z).h(E).window_resize(ResizeEdge::South))
        .child(e("w").pin(z, c, None, c).w(E).window_resize(ResizeEdge::West)).child(e("e").pin(None, c, z, c).w(E).window_resize(ResizeEdge::East))
        .child(e("nw").pin(z, z, None, None).size(C, C).window_resize(ResizeEdge::NorthWest)).child(e("ne").pin(None, z, z, None).size(C, C).window_resize(ResizeEdge::NorthEast))
        .child(e("sw").pin(z, None, None, z).size(C, C).window_resize(ResizeEdge::SouthWest)).child(e("se").pin(None, None, z, z).size(C, C).window_resize(ResizeEdge::SouthEast))
}
/// Hears when another theme is put on, or it goes from light to dark. It sleeps meanwhile.
fn watch_theme<S: Own>(h: AppHandle<S>) {
    std::thread::spawn(move || {
        let Ok(mut at) = inotify::Inotify::init() else { return };
        if at.watches().add(theme::state(), inotify::WatchMask::CLOSE_WRITE | inotify::WatchMask::MOVED_TO).is_err() { return; }
        let mut room = [0; 4096];
        while let Ok(all) = at.read_events_blocking(&mut room) {
            let ours = all.filter_map(|e| e.name).any(|n| n == "theme" || n == "mode-now");
            if ours { h.update(|s, tx| s.dress(tx)); }
        }
    });
}

/// Opens the window of an app and stays until it is closed. `spec` says how it is, without the fonts; `new` makes it, already with its `Kit` at work;
/// `leave` says whether it can be closed now.
pub fn run<S: Own>(id: &'static str, spec: AppSpec<S>, new: impl FnOnce(AppHandle<S>) -> S + 'static, leave: fn(&mut S, &mut Tx) -> CloseResponse) {
    let first = Theme::read();
    rune::set_app_id(id);
    let app = rune::App::new(AppSpec { fonts: first.fonts(), families: (first.family(), "ui-monospace"), ..spec }).window_options(WindowOptions::default().borderless(true))
        .on_close_request(leave);
    let handle = app.handle();
    app.init(move || {
        let mut s = new(handle.clone());
        let wake = handle.clone();
        s.pictures = Pictures::new(move || wake.update(|_, _| {}));
        watch_theme(handle.clone());
        s.handle = Some(handle);
        s
    }).run();
}
