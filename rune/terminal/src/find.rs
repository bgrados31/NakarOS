//! Floating search overlay in the top-right corner of the terminal paper (apps/terminal/nacre/Find.qml).
use crate::*;
use nakar_kit::parts::*;
use rune::{El, Key, KeyEvent, TextEdit, Tx, edit_access, el, row, text};

pub fn view(s: &App, w: f32, rim: f32) -> Option<El> {
    if !s.find_open { return None; }
    let t = &s.theme;
    let total = s.find_info.total;
    let current = s.find_info.current;
    let query = s.typed("find");
    let none = !query.is_empty() && total == 0;
    let field_w = (w - 260.0).clamp(80.0, 220.0);

    let inp = input(t, "find", s.kit.typed.get("find").unwrap_or(&s.nothing), &say("Search"), false)
        .color(if none { t.danger } else { t.text })
        .autofocus()
        .on_edit(edit_access(|s: &mut App| s.kit.typed.entry("find").or_insert_with(|| TextEdit::new(""))))
        .on_input_key(|s: &mut App, e: &KeyEvent, tx: &mut Tx| match &e.key {
            Key::Escape => {
                s.close_find(tx);
                true
            }
            Key::Enter => {
                // Match QML: Enter goes to the previous match (upward), Shift+Enter to the next
                s.step_find(if e.mods.shift { 1 } else { -1 });
                true
            }
            Key::Up => { s.step_find(-1); true }
            Key::Down => { s.step_find(1); true }
            _ => false,
        });

    let count = if query.is_empty() {
        String::new()
    } else if total == 0 {
        "0".into()
    } else {
        format!("{current}/{total}") // untranslated
    };
    // Fixed button slots: disabled prev/next stay faded in place without shifting siblings
    let step_btn = |sign: &'static str, key: &'static str, tip: &'static str, dir: i8| {
        if total > 0 {
            Button::sign(sign, say(tip)).size(32.0).faint().go(s, key, move |s, _| s.step_find(dir))
        } else {
            row().key(key).size(32.0, 32.0).center().a11y_hidden().child(icon(sign, 15.0, t.ink(0.18)))
        }
    };

    Some(
        el().key("find-pos")
            .pin(None, Some(window::UNDER + 12.0), Some(rim + 12.0), None)
            .child(
                glass(t, 22.0, 0.90).key("find-bar").h(44.0).px(4.0).center_y()
                    .child(
                        row().gap(2.0).center_y()
                            .child(row().size(34.0, 32.0).center().a11y_hidden().child(icon("search", 16.0, t.muted)))
                            .child(el().w(field_w).child(inp))
                            .child(row().w(52.0).pr(4.0).justify_end().child(text(count).font(font(12.0, 560.0)).color(if none { t.danger } else { t.muted })))
                            .child(step_btn("up", "find-prev", "Previous", -1))
                            .child(step_btn("chev", "find-next", "Next", 1))
                            .child(Button::sign("close", say("Close")).size(32.0).faint().go(s, "find-close", |s, tx| {
                                s.close_find(tx);
                            })),
                    ),
            ),
    )
}
