//! Albums page: "My albums" (with New album card + 3-photo collages) and "Folders".
use crate::App;
use crate::grid::TOP_UNDER;
use crate::model::{AlbumView, plural_items};
use nakar_kit::{
    blood,
    parts::{GUTTER, RIM, font, icon, quiet, title_font},
    words::say,
};
use rune::{Cursor, El, ScrollSpec, SurfaceFit, Tx, col, el, row, text};

pub fn render_albums(s: &App, w: f32, h: f32, bottom_inset: f32) -> El {
    let rim = if w < 620.0 { 10.0 } else { RIM };
    let room = (w - 2.0 * rim).max(160.0);
    let (cols, cw, _) = blood::music_grid(room, 212.0, 2, GUTTER);
    let cols = cols.max(1);
    let t = &s.theme;

    let my_albums = s.user_albums();
    let folders = s.folders();

    let mut content = col().w(room).shrink_by(0.0).gap(24.0).pb(bottom_inset);

    // My albums shelf (index 0 = "+ New album")
    let total_own = 1 + my_albums.len();
    content = content.child(render_shelf(
        s,
        say("My albums"),
        total_own,
        cols,
        cw,
        |idx| if idx == 0 { None } else { my_albums.get(idx - 1) },
        t,
    ));

    if !folders.is_empty() {
        content = content.child(render_shelf(
            s,
            say("Folders"),
            folders.len(),
            cols,
            cw,
            |idx| folders.get(idx),
            t,
        ));
    }

    col()
        .key("albums-scroll")
        .absolute(0.0, TOP_UNDER)
        .size(w, (h - TOP_UNDER).max(100.0))
        .px(rim)
        .scroll(ScrollSpec::default())
        .child(content)
}

fn render_shelf<'a>(
    s: &App,
    title: String,
    count: usize,
    cols: usize,
    cw: f32,
    get: impl Fn(usize) -> Option<&'a AlbumView>,
    t: &nakar_kit::theme::Theme,
) -> El {
    let mut shelf = col().w_full().gap(10.0);
    shelf = shelf.child(
        row()
            .w_full()
            .h(30.0)
            .center_y()
            .gap(8.0)
            .child(text(title.clone()).font(title_font(&s.kit, 18.0)).color(t.text))
            .child(quiet(t, count.saturating_sub(usize::from(get(0).is_none())).to_string())),
    );

    let mut rows_col = col().w_full().gap(20.0);
    let mut i = 0;
    while i < count {
        let mut r = row().w_full().gap(GUTTER);
        for c in 0..cols {
            let idx = i + c;
            if idx < count {
                r = r.child(album_card(s, get(idx), cw, &format!("{title}-{idx}")));
            } else {
                r = r.child(el().size(cw, 1.0));
            }
        }
        rows_col = rows_col.child(r);
        i += cols;
    }
    shelf.child(rows_col)
}

fn album_card(s: &App, album: Option<&AlbumView>, cw: f32, key_id: &str) -> El {
    let t = &s.theme;
    let top_h = (cw * 0.78).round();
    let g = 5.0;

    let Some(alb) = album else {
        return col()
            .key(format!("alb-new-{key_id}"))
            .role("button")
            .label(say("New album"))
            .w(cw)
            .gap(8.0)
            .cursor(Cursor::Pointer)
            .on_press(|s: &mut App, tx: &mut Tx| s.open_new_album_prompt(vec![], tx))
            .child(
                el().size(cw, top_h)
                    .radius(20.0)
                    .fill(t.ink(0.05))
                    .hover(t.ink(0.09))
                    .center()
                    .child(
                        el().size(52.0, 52.0)
                            .radius(26.0)
                            .fill(t.soft())
                            .center()
                            .child(icon("plus", 26.0, t.accent_text)),
                    ),
            )
            .child(
                col()
                    .gap(2.0)
                    .child(text(say("New album")).font(font(14.5, 650.0)).color(t.text).truncate())
                    .child(quiet(t, say("Group photos without moving them")).truncate()),
            );
    };

    let list = &alb.items;
    let many = list.len() > 2;
    let mut collage = el().size(cw, top_h).radius(20.0).clip_rounded(20.0);

    if many {
        let lw = (cw * 0.64).round();
        let rw = (cw - lw - g).max(16.0);
        let rh = ((top_h - g) * 0.5).max(16.0);
        collage = collage
            .child(thumb_box(s, list.first(), 0.0, 0.0, lw, top_h, 16.0))
            .child(thumb_box(s, list.get(1), lw + g, 0.0, rw, rh, 12.0))
            .child(thumb_box(s, list.get(2), lw + g, rh + g, rw, rh, 12.0));
    } else {
        collage = collage.child(thumb_box(s, list.first(), 0.0, 0.0, cw, top_h, 20.0));
    }

    let id = alb.id.clone();
    let name = alb.name.clone();
    let own = alb.own;
    col()
        .key(format!("alb-{key_id}"))
        .role("button")
        .label(alb.name.clone())
        .w(cw)
        .gap(8.0)
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut App, tx: &mut Tx| s.open_album(&id, tx))
        .on_secondary_press(move |s: &mut App, e, _| {
            if own {
                s.open_album_menu(&name, e.x, e.y);
            }
        })
        .child(collage)
        .child(
            col()
                .gap(2.0)
                .child(text(alb.name.clone()).font(font(14.5, 650.0)).color(t.text).truncate())
                .child(quiet(t, plural_items(alb.items.len())).truncate()),
        )
}

fn thumb_box(
    s: &App,
    it: Option<&crate::model::PhotoItem>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
) -> El {
    let t = &s.theme;
    let mut b = el()
        .absolute(x, y)
        .size(w, h)
        .radius(r)
        .clip_rounded(r)
        .fill(t.ink(0.07));
    if let Some(item) = it
        && let Some(px) = s.thumb_pixels(item, w, h)
    {
        b = b.pixels_fit(&px, SurfaceFit::Fill);
    } else {
        b = b.center().child(icon("albums", 22.0, t.muted.alpha(0.65)));
    }
    b
}
