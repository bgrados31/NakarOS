//! The window without a frame of the system: its background, its edges, its three buttons, the line that says how something went, and how it is started.
use crate::{Kit, Own, parts::*, pictures::Pictures, theme::{self, Theme}, words::say};
use rune::{AppHandle, AppSpec, CloseResponse, Color, El, ResizeEdge, ScrollSpec, SurfaceFit, Transition, Tx, WindowOptions, col, el, row, text};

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
/// Smaller, bigger and close. `close` may say no. The keyboard has its own keys for them, and never lands on them: when a button that had it goes away,
/// it would jump to these, and the space bar would close the window.
/// In a very narrow window there is no room for the one that makes it bigger: a double click on the top does it.
pub fn buttons<S: Own>(s: &S, narrow: bool, max: bool, close: impl Fn(&mut S, &mut Tx) + 'static) -> El {
    row().key("window-buttons").h(44.0).px(4.0).center_y().radius(22.0).fill(s.theme.glass()).shadow(3.0, 14.0, Color::BLACK.alpha(0.08))
        .child(Button::sign("min", say("Minimize")).go(s, "min", |_, tx| tx.minimize()).focusable(false))
        .children((!narrow).then(|| Button::sign(if max { "unmax" } else { "max" }, say("Maximize")).go(s, "max", |_, tx| tx.toggle_maximized()).focusable(false)))
        .child(Button::sign("close", say("Close")).go(s, "close", close).focusable(false))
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
/// How tall the top bar is, with its margins.
pub const UNDER: f32 = 44.0 + 2.0 * RIM;
/// The top of a window: its sign and its name, its pages, the tools of the one in sight, and the three buttons.
pub fn top<S: Own>(s: &S, w: f32, max: bool, (sign, name): (&str, String), pages: Option<El>, tools: Vec<El>) -> El {
    let t = &s.theme;
    let mut r = row().key("top").absolute(RIM, 0.0).w(w - 2.0 * RIM).h(UNDER).gap(4.0).center_y().window_drag();
    if w >= 480.0 || pages.is_none() {
        r = r.child(row().h(36.0).gap(8.0).pr(12.0).center_y().min_w(0.0).shrink().child(icon(sign, 21.0, t.accent_text)).children((w >= 760.0 || pages.is_none()).then(|| text(name).key("title").role("heading").font(title_font(s, 18.0)).color(t.text).truncate())));
    }
    r.children(pages).child(el().grow(1.0)).children(tools).child(buttons(s, w < 340.0, max, |_, tx| tx.quit()))
}
/// What goes under the top, from edge to edge, and moves with the wheel.
pub fn page(key: &str, w: f32, h: f32, inside: El) -> El {
    col().key(key.to_owned()).absolute(0.0, UNDER).size(w, h - UNDER).px(RIM).scroll(ScrollSpec::default()).child(inside.w(w - 2.0 * RIM).shrink_by(0.0).pb(RIM))
}
/// Calls when one of these files of a folder changes. It sleeps meanwhile.
pub fn watch<S: 'static>(h: AppHandle<S>, folder: std::path::PathBuf, names: &'static [&'static str], changed: fn(&mut S, &mut Tx)) {
    std::thread::spawn(move || {
        let Ok(mut at) = inotify::Inotify::init() else { return };
        if at.watches().add(folder, inotify::WatchMask::CLOSE_WRITE | inotify::WatchMask::MOVED_TO).is_err() { return; }
        let mut room = [0; 4096];
        while let Ok(all) = at.read_events_blocking(&mut room) {
            let ours = all.filter_map(|e| e.name).any(|n| n.to_str().is_some_and(|n| names.contains(&n)));
            if ours { h.update(changed); }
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
        watch(handle.clone(), theme::state(), &["theme", "mode-now"], |s: &mut S, tx| s.dress(tx));
        s.handle = Some(handle);
        s
    }).run();
}
