//! What is written in Blood (blood/nakar). The only place that calls outside Rust.
#![allow(unsafe_code)]

unsafe extern "C" {
    fn nakar_find(query: *const u8, query_n: usize, lines: *const u8, lines_n: usize, out: *mut u32, out_n: usize) -> u64;
    fn nakar_nacre(tones: *const u8, tones_n: usize, strength: f32, w: u32, h: u32, out: *mut u8, out_n: usize) -> u8;
    fn nakar_land(d: *mut i32, d_n: usize, who: u64, pull: i64);
    fn nakar_settle(d: *mut i32, d_n: usize, first: u64);
    fn nakar_grown(d: *mut i32, d_n: usize, who: u64, w: i64, h: i64);
    fn nakar_nako(s: *mut f32, s_n: usize, act: u32, how: u32, gx: f32, gy: f32, dt: f32, out: *mut f32, out_n: usize) -> u8;
    fn nakar_pad_press(d: *mut u8, d_n: usize, spot: *mut u64, spot_n: usize, key: *const u8, key_n: usize, fresh: u8);
    fn nakar_pad_tidy(d: *const u8, d_n: usize, comma: u8, out: *mut u8, out_n: usize) -> u64;
    fn nakar_pad_waits(d: *const u8, d_n: usize, at: u64) -> u8;
    fn nakar_next_ring(at: *const i64, at_n: usize, today: u64, days: u8, set: i64, from: i64) -> i64;
    fn nakar_count(c: *mut i64, c_n: usize, what: u8, now: i64);
    fn nakar_span(ms: i64, out: *mut u8, out_n: usize) -> u64;
    fn nakar_exact(ms: i64, comma: u8, out: *mut u8, out_n: usize) -> u64;
    fn nakar_laps(marks: *const i64, marks_n: usize, took: *mut i64, took_n: usize, ends: *mut i64, ends_n: usize);
    fn nakar_ceiling(most: f64) -> f64;
    fn nakar_heat(v: f64, least: f64, most: f64) -> f64;
    fn nakar_rank(by: *const f64, by_n: usize, then: *const f64, then_n: usize, up: u8, out: *mut u32, out_n: usize);
    fn nakar_trace(points: *const f64, points_n: usize, top: f64, room: u64, out: *mut f32, out_n: usize);
    fn nakar_ini_get(d: *const u8, d_n: usize, header: *const u8, header_n: usize, key: *const u8, key_n: usize, out: *mut u8, out_n: usize) -> i64;
    fn nakar_term_new(rows: u64, cols: u64, dark: u8) -> u64;
    fn nakar_term_free(h: u64);
    fn nakar_term_set_palette(h: u64, rgb: *const u8, rgb_n: usize, dark: u8);
    fn nakar_term_feed(h: u64, data: *const u8, data_n: usize, out: *mut u8, out_n: usize) -> u64;
    fn nakar_term_copy_buf(h: u64, which: u8, out: *mut u8, out_n: usize) -> u64;
    fn nakar_term_resize(h: u64, rows: u64, cols: u64, px_w: u32, px_h: u32);
    fn nakar_term_scroll(h: u64, kind: u8, val: i64);
    fn nakar_term_clear(h: u64);
    fn nakar_term_snapshot(h: u64, out: *mut u8, out_n: usize) -> u64;
    fn nakar_term_encode_key(h: u64, kind: u8, code: u32, mods: u8, out: *mut u8, out_n: usize) -> u64;
    fn nakar_term_encode_mouse(h: u64, action: u8, button: u8, col: u32, row: u32, mods: u8, out: *mut u8, out_n: usize) -> u64;
    fn nakar_term_encode_paste(h: u64, text: *const u8, text_n: usize, out: *mut u8, out_n: usize) -> u64;
    fn nakar_term_select(h: u64, kind: u8, r0: i64, c0: u64, r1: i64, c1: u64);
    fn nakar_term_selected_text(h: u64, out: *mut u8, out_n: usize) -> u64;
    fn nakar_term_search(h: u64, needle: *const u8, needle_n: usize, dir: i8, info: *mut i64, info_n: usize) -> u64;
    fn nakar_term_link_at(h: u64, vis_row: u64, col: u64, out: *mut u8, out_n: usize) -> u64;
    fn nakar_pane_layout(nodes: *const i32, nodes_n: usize, children: *const i32, children_n: usize, weights: *const f64, weights_n: usize, root: u64, rects: *mut f64, rects_n: usize, divs: *mut f64, divs_n: usize) -> u64;
    fn nakar_pane_clamp(pos: f64, from: f64, to: f64) -> f64;
    fn nakar_cap_fit(box_w: f64, box_h: f64, img_w: f64, img_h: f64, pad: f64, max_scale: f64, out: *mut f64, out_n: usize);
    fn nakar_cap_constrain(sx: f64, sy: f64, ix: f64, iy: f64, img_w: f64, img_h: f64, square: u8, out: *mut f64, out_n: usize);
    fn nakar_cap_arrow_geom(x1: f64, y1: f64, x2: f64, y2: f64, width: f64, out: *mut f64, out_n: usize) -> u8;
    fn nakar_cap_hit_test(x: f64, y: f64, slack: f64, kinds: *const u8, kinds_n: usize, meta: *const f64, meta_n: usize, pts: *const f64, pts_n: usize, pt_spans: *const u32, pt_spans_n: usize) -> i32;
    fn nakar_cap_clamp_crop(x: f64, y: f64, w: f64, h: f64, img_w: i32, img_h: i32, out: *mut i32, out_n: usize) -> u8;
    fn nakar_themes_grid(avail_w: f64, list_len: u32, max_rows: u32, has_add: u8, out: *mut f64, out_n: usize);
    fn nakar_themes_lock_layout(w: f64, h: f64, place: u8, big: f64, stack: u8, out: *mut f64, out_n: usize);
    fn nakar_themes_search(query: *const u8, query_n: usize, lines: *const u8, lines_n: usize, out: *mut u32, out_n: usize) -> u64;
    fn nakar_themes_stem_name(path: *const u8, path_n: usize, out: *mut u8, out_n: usize) -> u64;
    fn nakar_music_clock(ms: i64, out: *mut u8, out_n: usize) -> u64;
    fn nakar_music_active_lyric(times_ms: *const i64, times_n: usize, pos_ms: i64, lead_ms: i64) -> i32;
    fn nakar_music_active_chapter(starts_ms: *const i64, starts_n: usize, pos_ms: i64) -> i32;
    fn nakar_music_eq_preset(preset_id: u8, out: *mut f64, out_n: usize) -> u8;
    fn nakar_music_eq_from_y(y: f64, height: f64) -> f64;
    fn nakar_music_grid(avail_w: f64, want: f64, least: u32, gap: f64, out: *mut f64, out_n: usize);
    fn nakar_music_seed_rgb(seed: *const u8, seed_n: usize, dark: u8, out: *mut u8, out_n: usize);
    fn nakar_music_next_repeat(cur: u8) -> u8;
    fn nakar_music_step_rate(cur: f64, delta: f64) -> f64;
    fn nakar_player_shuffle_indices(n: u64, keep: i64, seed: u64, out: *mut u32, out_n: usize) -> u64;
    fn nakar_player_mend_order(old_order: *const u32, old_n: usize, cur_id: u32, cur_items: *const u32, cur_n: usize, seed: u64, out: *mut u32, out_n: usize) -> u64;
    fn nakar_player_queue_move(len: u64, from: u64, to: u64, out: *mut u32, out_n: usize) -> u64;
    fn nakar_player_step_speed(cur: f64, delta: i32, wrap: u8) -> f64;
    fn nakar_player_nearest_speed(rate: f64) -> f64;
    fn nakar_player_sleep_dim(sleep_at_ms: i64, now_ms: i64) -> f64;
    fn nakar_player_sleep_mins(sleep_at_ms: i64, now_ms: i64) -> i64;
    fn nakar_player_resume_pos(dur_ms: i64, pos_ms: i64) -> i64;
    fn nakar_player_span_hm(total_ms: i64, out: *mut i64, out_n: usize);
    fn nakar_player_search(query: *const u8, query_n: usize, lines: *const u8, lines_n: usize, out: *mut u32, out_n: usize) -> u64;
    fn nakar_gallery_grid_layout(aspects: *const f64, aspects_n: usize, count: u64, room: f64, row_h: f64, zoom: u8, by_kind: u8, sec_starts: *const u32, sec_starts_n: usize, sec_counts: *const u32, sec_counts_n: usize, sec_n: u64, out_rows: *mut f64, out_rows_n: usize, out_heads: *mut f64, out_heads_n: usize, out_cells: *mut f64, out_cells_n: usize, out_counts: *mut u64, out_counts_n: usize) -> f64;
    fn nakar_gallery_crop_move(box_in: *const f64, box_n: usize, dx: f64, dy: f64, out: *mut f64, out_n: usize);
    fn nakar_gallery_crop_pull(was: *const f64, was_n: usize, sx: i32, sy: i32, dx: f64, dy: f64, ratio: f64, canvas_w: f64, canvas_h: f64, out: *mut f64, out_n: usize);
    fn nakar_gallery_crop_turn(crop: *const f64, crop_n: usize, dir: i32, out: *mut f64, out_n: usize);
    fn nakar_gallery_crop_flip(crop: *const f64, crop_n: usize, vertical: u8, out: *mut f64, out_n: usize);
    fn nakar_gallery_crop_fit_ratio(ratio: f64, canvas_w: f64, canvas_h: f64, out: *mut f64, out_n: usize);
    fn nakar_gallery_straighten_scale(angle_deg: f64, w: f64, h: f64) -> f64;
    fn nakar_gallery_zoom_point(cur_k: f64, new_k: f64, nat_w: f64, nat_h: f64, view_w: f64, view_h: f64, scroll_x: f64, scroll_y: f64, px: f64, py: f64, out: *mut f64, out_n: usize);
    fn nakar_gallery_search(query: *const u8, query_n: usize, lines: *const u8, lines_n: usize, favs: *const u8, favs_n: usize, out: *mut u32, out_n: usize) -> u64;
    fn nakar_gallery_sub_at(starts: *const i64, starts_n: usize, ends: *const i64, ends_n: usize, count: u64, pos_ms: i64) -> i64;
    fn nakar_gallery_resume_keep(dur_ms: i64, pos_ms: i64) -> i64;
    fn nakar_files_natural_cmp(a: *const u8, a_n: usize, b: *const u8, b_n: usize) -> i32;
    fn nakar_files_kind_of(ext: *const u8, ext_n: usize) -> i32;
    fn nakar_files_columns_layout(width: f64, want_w: f64, gutter: f64, out: *mut f64, out_n: usize);
    fn nakar_files_list_columns(card_w: f64, out: *mut f64, out_n: usize);
    fn nakar_files_common_prefix(names_nul: *const u8, names_n: usize, count: i32, out: *mut u8, out_n: usize) -> i32;
    fn nakar_files_batch_stem(mode: i32, stem: *const u8, stem_n: usize, idx: i32, start_at: i32, total: i32, a: *const u8, a_n: usize, b: *const u8, b_n: usize, match_case: i32, out: *mut u8, out_n: usize) -> i32;
    fn nakar_files_glob_match(pattern: *const u8, pattern_n: usize, name: *const u8, name_n: usize) -> i32;
    fn nakar_files_search_match(query: *const u8, query_n: usize, name: *const u8, name_n: usize) -> i32;
    fn nakar_files_date_band(mtime_ms: i64, day_start_ms: i64, year_start_ms: i64) -> i32;
    fn nakar_files_drop_valid(srcs_nul: *const u8, srcs_n: usize, dest: *const u8, dest_n: usize, is_recent: i32, is_starred: i32) -> i32;
    fn nakar_docs_group_of(ext: *const u8, ext_n: usize) -> i32;
    fn nakar_docs_date_band(when_ms: i64, day_start_ms: i64) -> i32;
    fn nakar_docs_paper_format(w_pt: f64, h_pt: f64, out_mm: *mut i32, out_n: usize) -> i32;
    fn nakar_docs_col_letter(col_idx: i32, out: *mut u8, out_n: usize) -> i32;
    fn nakar_docs_zoom_step(cur_percent: i32, dir: i32) -> i32;
    fn nakar_docs_word_count(text: *const u8, text_n: usize) -> i32;
    fn nakar_docs_line_col(text: *const u8, text_n: usize, byte_pos: i32, out: *mut i32, out_n: usize);
    fn nakar_docs_smart_newline(line: *const u8, line_n: usize, prose: i32, out: *mut u8, out_n: usize) -> i32;
    fn nakar_docs_straight_point(ax: f64, ay: f64, qx: f64, qy: f64, is_line: i32, out: *mut f64, out_n: usize);
    fn nakar_docs_find_folded(haystack: *const u8, hay_n: usize, needle: *const u8, ned_n: usize, start_byte: i32, out: *mut i32, out_n: usize) -> i32;
    fn nakar_pkgs_is_archive_name(name: *const u8, name_n: usize) -> i32;
    fn nakar_pkgs_archive_stem_len(name: *const u8, name_n: usize) -> i32;
    fn nakar_pkgs_clean_name(s: *const u8, s_n: usize, out: *mut u8, out_n: usize) -> i32;
    fn nakar_pkgs_next_copy_name(file: *const u8, file_n: usize, fmt: *const u8, fmt_n: usize, out: *mut u8, out_n: usize) -> i32;
    fn nakar_pkgs_savings_pct(uncompressed: u64, packed: u64) -> i32;
    fn nakar_pkgs_ratio_bps(uncompressed: u64, packed: u64) -> i32;
    fn nakar_pkgs_format_caps(fmt: *const u8, fmt_n: usize) -> i32;
    fn nakar_pkgs_jar_hue(seed: *const u8, seed_n: usize) -> i32;
    fn nakar_store_short_num(n: u64, use_comma: i32, out: *mut u8, out_n: usize) -> i32;
    fn nakar_store_short_license(lic: *const u8, lic_n: usize, out: *mut u8, out_n: usize, out_len: *mut i32, out_len_n: usize) -> i32;
    fn nakar_store_grid_cols(room: f64, want: f64, least: i32, gutter: f64, out: *mut f64, out_n: usize);
    fn nakar_store_shot_layout(room: f64, count: i32, gutter: f64, out: *mut f64, out_n: usize);
    fn nakar_store_eta_parts(secs: i64, out: *mut i32, out_n: usize);
    fn nakar_store_usage_band(last_usage: i64, days_unused: i32, unused_flag: i32, installed_in: i64) -> i32;
    fn nakar_store_icon_hue(seed: *const u8, seed_n: usize) -> i32;
    fn nakar_installer_login_name(raw: *const u8, raw_n: usize, out: *mut u8, out_n: usize) -> i32;
    fn nakar_installer_host_valid(host: *const u8, host_n: usize) -> i32;
    fn nakar_installer_locale_pick(tongue: *const u8, t_n: usize, country: *const u8, c_n: usize, fb: *const u8, fb_n: usize, csv: *const u8, csv_n: usize, out: *mut u8, out_n: usize) -> i32;
    fn nakar_installer_share_least_mib(use_kind: i32) -> i64;
    fn nakar_installer_share_want_mib(use_kind: i32, free_mib: i64, has_home: i32) -> i64;
    fn nakar_installer_strip_widths(sizes: *const i64, sizes_n: usize, total_w: f64, gap: f64, min_w: f64, out: *mut f64, out_n: usize) -> i32;
    fn nakar_installer_eta_minutes(done: f64, spent_secs: f64, active_stage: i32) -> i32;
}

/// The numbers of the best lines, the best first. A line: title, tab, description, tab, other words.
pub fn find(query: &str, lines: &str, most: usize) -> Vec<usize> {
    let mut out = vec![0u32; most];
    // SAFETY: each pointer goes with its own length, and `out` belongs only to this call
    let n = unsafe { nakar_find(query.as_ptr(), query.len(), lines.as_ptr(), lines.len(), out.as_mut_ptr(), out.len()) };
    out.truncate((n as usize).min(most));
    out.into_iter().map(|i| i as usize).collect()
}

/// The mother-of-pearl of the background: `tones` is the ground and three reflections.
pub fn nacre(tones: [[u8; 3]; 4], strength: f32, w: u32, h: u32) -> Vec<u8> {
    let mut out = vec![255u8; (w * h * 4) as usize];
    let tones = tones.as_flattened();
    // SAFETY: as above
    unsafe { nakar_nacre(tones.as_ptr(), tones.len(), strength, w, h, out.as_mut_ptr(), out.len()) };
    out
}

/// A screen on the table: x, y, width and height.
pub type Spot = [i32; 4];
/// Where `who` would stay if it were let go here, lined up with what is nearer than `pull`.
pub fn land(all: &mut [Spot], who: usize, pull: i32) {
    let d = all.as_flattened_mut();
    // SAFETY: as above
    unsafe { nakar_land(d.as_mut_ptr(), d.len(), who as u64, pull.into()) }
}
/// All together again, without gaps, from `first` outwards.
pub fn settle(all: &mut [Spot], first: usize) {
    let d = all.as_flattened_mut();
    // SAFETY: as above
    unsafe { nakar_settle(d.as_mut_ptr(), d.len(), first as u64) }
}
/// `who` was `w` × `h` and has another size: what was beside it stays beside it.
pub fn grown(all: &mut [Spot], who: usize, w: i32, h: i32) {
    let d = all.as_flattened_mut();
    // SAFETY: as above
    unsafe { nakar_grown(d.as_mut_ptr(), d.len(), who as u64, w.into(), h.into()) }
}

/// Nako, one step later: what it remembers, what it is asked, where it looks and how long has gone by. False when it is at rest.
pub fn nako(s: &mut [f32; 64], act: u32, how: u32, look: [f32; 2], dt: f32, out: &mut [[f32; 4]; 12]) -> bool {
    let out = out.as_flattened_mut();
    // SAFETY: as above
    unsafe { nakar_nako(s.as_mut_ptr(), s.len(), act, how, look[0], look[1], dt, out.as_mut_ptr(), out.len()) != 0 }
}

/// A key of the calculator, on what is written with the caret at `at` (in bytes). `fresh`: what is written is a result.
pub fn pad_press(text: &str, at: usize, key: &str, fresh: bool) -> (String, usize) {
    let mut d = text.as_bytes().to_vec();
    let mut spot = [d.len() as u64, at.min(d.len()) as u64];
    d.resize(d.len() + key.len() + 1, 0);
    // SAFETY: as above
    unsafe { nakar_pad_press(d.as_mut_ptr(), d.len(), spot.as_mut_ptr(), spot.len(), key.as_ptr(), key.len(), fresh.into()) };
    d.truncate(spot[0] as usize);
    (String::from_utf8_lossy(&d).into_owned(), spot[1] as usize)
}
/// The signs as they are drawn: 3*4 is 3×4.
pub fn pad_tidy(text: &str, comma: bool) -> String {
    let mut out = vec![0u8; text.len() * 3 + 1];
    // SAFETY: as above
    let n = unsafe { nakar_pad_tidy(text.as_ptr(), text.len(), comma.into(), out.as_mut_ptr(), out.len()) };
    out.truncate(n as usize);
    String::from_utf8_lossy(&out).into_owned()
}
/// Is a value expected at `at`, after an operator?
pub fn pad_waits(text: &str, at: usize) -> bool {
    // SAFETY: as above
    unsafe { nakar_pad_waits(text.as_ptr(), text.len(), at.min(text.len()) as u64) != 0 }
}

/// Next time an alarm rings after `from`, or 0. `at`: its hour today and the days that follow; `days`: those it repeats, one bit each (0, Sunday).
pub fn next_ring(at: &[i64; 8], today: u32, days: u8, set: i64, from: i64) -> i64 {
    // SAFETY: as above
    unsafe { nakar_next_ring(at.as_ptr(), at.len(), today.into(), days, set, from) }
}
/// A timer (how long it is, when it ends, what was left when it was stopped) after `what`: 0 stop or go on, 1 one more minute, 2 again.
pub fn count(mut c: [i64; 3], what: u8, now: i64) -> [i64; 3] {
    // SAFETY: as above
    unsafe { nakar_count(c.as_mut_ptr(), c.len(), what, now) };
    c
}
/// 754000 is 12:34.
pub fn span(ms: i64) -> String {
    let mut out = vec![0u8; 32];
    // SAFETY: as above
    let n = unsafe { nakar_span(ms, out.as_mut_ptr(), out.len()) };
    out.truncate(n as usize);
    String::from_utf8_lossy(&out).into_owned()
}
/// With tenths: 1:02,3.
pub fn exact(ms: i64, comma: bool) -> String {
    let mut out = vec![0u8; 32];
    // SAFETY: as above
    let n = unsafe { nakar_exact(ms, comma.into(), out.as_mut_ptr(), out.len()) };
    out.truncate(n as usize);
    String::from_utf8_lossy(&out).into_owned()
}
/// How long each lap took, and which was the fastest and the slowest (-1 when there are few).
pub fn laps(marks: &[i64]) -> (Vec<i64>, [i64; 2]) {
    let (mut took, mut ends) = (vec![0; marks.len()], [-1; 2]);
    // SAFETY: as above
    unsafe { nakar_laps(marks.as_ptr(), marks.len(), took.as_mut_ptr(), took.len(), ends.as_mut_ptr(), ends.len()) };
    (took, ends)
}
/// The order of a list by `by`, and by `then` those that are the same.
pub fn rank(by: &[f64], then: &[f64], up: bool) -> Vec<usize> {
    assert_eq!(by.len(), then.len());
    let mut out = vec![0u32; by.len()];
    // SAFETY: as above
    unsafe { nakar_rank(by.as_ptr(), by.len(), then.as_ptr(), then.len(), up.into(), out.as_mut_ptr(), out.len()) };
    out.into_iter().map(|i| i as usize).collect()
}
/// The last points of a line, from 0 to 1, against the right edge of one of `room` points. With `top` 0, the highest there is.
pub fn trace(points: &[f64], top: f64, room: u64) -> Vec<[f32; 2]> {
    let points = &points[points.len().saturating_sub(room as usize)..];
    let mut out = vec![[0f32; 2]; points.len()];
    let o = out.as_flattened_mut();
    // SAFETY: as above
    unsafe { nakar_trace(points.as_ptr(), points.len(), top, room, o.as_mut_ptr(), o.len()) };
    out
}

/// The top of a line that has none of its own, in bytes: a round number with some air.
pub fn ceiling(most: f64) -> f64 {
    // SAFETY: only numbers
    unsafe { nakar_ceiling(most) }
}
/// How much a number stands out, from 0 to 1.
pub fn heat(v: f64, least: f64, most: f64) -> f32 {
    // SAFETY: only numbers
    unsafe { nakar_heat(v, least, most) as f32 }
}

/// A value of a settings file (`[Section]`, `key=value`).
pub fn ini(d: &[u8], section: &str, key: &str) -> Option<String> {
    let header = format!("[{section}]");
    let mut out = vec![0u8; d.len().max(1)];
    // SAFETY: as above; a value is never longer than its file
    let n = unsafe { nakar_ini_get(d.as_ptr(), d.len(), header.as_ptr(), header.len(), key.as_ptr(), key.len(), out.as_mut_ptr(), out.len()) };
    out.truncate(usize::try_from(n).ok()?);
    Some(String::from_utf8_lossy(&out).into_owned())
}

// ---- Terminal emulator (pure-Blood `vt`) ----

pub const ATTR_BOLD: u16 = 1;
pub const ATTR_DIM: u16 = 2;
pub const ATTR_ITALIC: u16 = 4;
pub const ATTR_REVERSE: u16 = 32;
pub const ATTR_HIDDEN: u16 = 64;
pub const ATTR_STRIKE: u16 = 128;
pub const ATTR_OVERLINE: u16 = 512;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TermEvent {
    Reply(Vec<u8>),
    Cwd(String),
    Title(String),
    CmdStart(String),
    CmdEnd(i32),
    CursorShape(u8),
    Notify(String, String),
    Bell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TermSel { pub r0: u32, pub c0: u32, pub r1: u32, pub c1: u32, pub kind: u8 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TermMatch { pub row: u32, pub c0: u32, pub c1: u32, pub active: bool }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TermBg { pub c0: u32, pub c1: u32, pub rgb: Option<[u8; 3]> }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TermRun { pub c0: u32, pub c1: u32, pub pinned: bool, pub attrs: u16, pub underline: u8, pub fg: Option<[u8; 3]>, pub bg: Option<[u8; 3]>, pub text: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TermRow { pub wrapped: bool, pub bg: Vec<TermBg>, pub runs: Vec<TermRun> }

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TermSnap {
    pub rows: u32,
    pub cols: u32,
    pub scrollback_len: u32,
    pub viewport_offset: u32,
    pub alt_screen: bool,
    pub mouse_tracking: bool,
    pub bracketed_paste: bool,
    pub app_cursor: bool,
    pub cursor_visible: bool,
    pub cursor_scrolled_away: bool,
    pub cursor_row: u32,
    pub cursor_col: u32,
    pub cursor_shape: u8,
    pub top_abs: u32,
    pub selection: Option<TermSel>,
    pub matches: Vec<TermMatch>,
    pub lines: Vec<TermRow>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TermSearch { pub total: usize, pub current: usize, pub abs_row: u64, pub start_col: u64, pub end_col: u64 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TermHitLink { pub is_url: bool, pub spans: Vec<(u32, u32, u32)>, pub text: String }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaneDivider { pub node: usize, pub child_i: usize, pub up: bool, pub x: f64, pub y: f64, pub long: f64, pub from: f64, pub to: f64 }

struct Reader<'a> { b: &'a [u8], at: usize }
impl<'a> Reader<'a> {
    fn new(b: &'a [u8]) -> Self { Reader { b, at: 0 } }
    fn u8(&mut self) -> Option<u8> { let v = *self.b.get(self.at)?; self.at += 1; Some(v) }
    fn u16(&mut self) -> Option<u16> { let s = self.b.get(self.at..self.at + 2)?; self.at += 2; Some(u16::from_le_bytes([s[0], s[1]])) }
    fn u32(&mut self) -> Option<u32> { let s = self.b.get(self.at..self.at + 4)?; self.at += 4; Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]])) }
    fn bytes(&mut self, n: usize) -> Option<&'a [u8]> { let s = self.b.get(self.at..self.at + n)?; self.at += n; Some(s) }
    fn str(&mut self) -> Option<String> { let n = self.u32()? as usize; Some(String::from_utf8_lossy(self.bytes(n)?).into_owned()) }
    fn color(&mut self) -> Option<Option<[u8; 3]>> {
        let tag = self.u8()?;
        let r = self.u8()?;
        let g = self.u8()?;
        let b = self.u8()?;
        Some((tag != 0).then_some([r, g, b]))
    }
}

/// Thread-pinned Blood terminal emulator handle (`std.hot` box). Must stay on the UI thread.
pub struct Term { handle: u64, _local: std::marker::PhantomData<*const ()> }

impl Term {
    pub fn new(rows: u64, cols: u64, dark: bool) -> Term {
        // SAFETY: pure Blood allocation returning an opaque handle (0 on failure)
        let handle = unsafe { nakar_term_new(rows.max(1), cols.max(1), u8::from(dark)) };
        assert!(handle != 0, "could not create Blood terminal handle");
        Term { handle, _local: std::marker::PhantomData }
    }
    fn copy_retry(&self, which: u8, mut buf: Vec<u8>, needed: usize) -> Vec<u8> {
        if needed == 0 { buf.clear(); return buf; }
        if needed > buf.len() {
            buf.resize(needed, 0);
            // SAFETY: valid handle and exclusive buffer of `needed` bytes
            unsafe { nakar_term_copy_buf(self.handle, which, buf.as_mut_ptr(), buf.len()) };
        } else {
            buf.truncate(needed);
        }
        buf
    }
    pub fn set_palette(&self, bg: [u8; 3], fg: [u8; 3], ansi: [[u8; 3]; 16], cursor: [u8; 3], dark: bool) {
        let mut flat = [0u8; 57];
        flat[0..3].copy_from_slice(&bg);
        flat[3..6].copy_from_slice(&fg);
        for (i, c) in ansi.iter().enumerate() { flat[6 + i * 3..9 + i * 3].copy_from_slice(c); }
        flat[54..57].copy_from_slice(&cursor);
        // SAFETY: valid handle and read-only 57-byte slice
        unsafe { nakar_term_set_palette(self.handle, flat.as_ptr(), flat.len(), u8::from(dark)) };
    }
    pub fn feed(&self, data: &[u8]) -> Vec<TermEvent> {
        let mut buf = vec![0u8; 2048];
        // SAFETY: valid handle, distinct input and output buffers
        let n = unsafe { nakar_term_feed(self.handle, data.as_ptr(), data.len(), buf.as_mut_ptr(), buf.len()) } as usize;
        let buf = self.copy_retry(0, buf, n);
        let mut out = Vec::new();
        let mut r = Reader::new(&buf);
        while let (Some(tag), Some(len)) = (r.u8(), r.u32()) {
            let Some(body) = r.bytes(len as usize) else { break };
            match tag {
                1 => out.push(TermEvent::Reply(body.to_vec())),
                2 => out.push(TermEvent::Cwd(String::from_utf8_lossy(body).into_owned())),
                3 => out.push(TermEvent::Title(String::from_utf8_lossy(body).into_owned())),
                4 => out.push(TermEvent::CmdStart(String::from_utf8_lossy(body).into_owned())),
                5 if body.len() >= 4 => out.push(TermEvent::CmdEnd(i32::from_le_bytes([body[0], body[1], body[2], body[3]]))),
                6 if !body.is_empty() => out.push(TermEvent::CursorShape(body[0])),
                7 => {
                    let parts = String::from_utf8_lossy(body);
                    let (title, msg) = parts.split_once('\0').unwrap_or((&parts, ""));
                    out.push(TermEvent::Notify(title.to_owned(), msg.to_owned()));
                }
                8 => out.push(TermEvent::Bell),
                _ => {}
            }
        }
        out
    }
    pub fn resize(&self, rows: u64, cols: u64, px_w: u32, px_h: u32) {
        // SAFETY: valid handle
        unsafe { nakar_term_resize(self.handle, rows.max(1), cols.max(1), px_w, px_h) };
    }
    /// `kind`: 0=Delta, 1=Top, 2=Bottom, 3=PageUp, 4=PageDown, 5=SetTopOffset.
    pub fn scroll(&self, kind: u8, val: i64) {
        // SAFETY: valid handle
        unsafe { nakar_term_scroll(self.handle, kind, val) };
    }
    pub fn clear(&self) {
        // SAFETY: valid handle
        unsafe { nakar_term_clear(self.handle) };
    }
    pub fn snapshot(&self) -> TermSnap {
        let mut buf = vec![0u8; 32768];
        // SAFETY: valid handle and exclusive output buffer
        let n = unsafe { nakar_term_snapshot(self.handle, buf.as_mut_ptr(), buf.len()) } as usize;
        let buf = self.copy_retry(1, buf, n);
        parse_snapshot(&buf).unwrap_or_default()
    }
    /// `kind`: 0=Char, 1=Enter, 2=Tab, 3=Backspace, 4=Escape, 5=Insert, 6=Delete,
    /// 7=Left, 8=Right, 9=Up, 10=Down, 11=Home, 12=End, 13=PageUp, 14=PageDown, 15=F(code).
    /// `mods`: bit 0=shift, 1=alt, 2=ctrl, 3=super.
    pub fn encode_key(&self, kind: u8, code: u32, mods: u8) -> Vec<u8> {
        let mut buf = vec![0u8; 64];
        // SAFETY: valid handle and exclusive output buffer
        let n = unsafe { nakar_term_encode_key(self.handle, kind, code, mods, buf.as_mut_ptr(), buf.len()) } as usize;
        buf.truncate(n.min(buf.len()));
        buf
    }
    /// `action`: 0=Press, 1=Release, 2=Move. `button`: 0=Left, 1=Middle, 2=Right, 3=WheelUp, 4=WheelDown, 5=WheelLeft, 6=WheelRight.
    pub fn encode_mouse(&self, action: u8, button: u8, col: u32, row: u32, mods: u8) -> Vec<u8> {
        let mut buf = vec![0u8; 64];
        // SAFETY: valid handle and exclusive output buffer
        let n = unsafe { nakar_term_encode_mouse(self.handle, action, button, col, row, mods, buf.as_mut_ptr(), buf.len()) } as usize;
        buf.truncate(n.min(buf.len()));
        buf
    }
    pub fn encode_paste(&self, text: &str) -> Vec<u8> {
        let mut buf = vec![0u8; text.len() + 32];
        // SAFETY: valid handle, distinct input and output buffers
        let n = unsafe { nakar_term_encode_paste(self.handle, text.as_ptr(), text.len(), buf.as_mut_ptr(), buf.len()) } as usize;
        buf.truncate(n.min(buf.len()));
        buf
    }
    /// `kind`: 0=clear, 1=Char, 2=Word, 3=Line, 4=All.
    pub fn select(&self, kind: u8, r0: i64, c0: u64, r1: i64, c1: u64) {
        // SAFETY: valid handle
        unsafe { nakar_term_select(self.handle, kind, r0, c0, r1, c1) };
    }
    pub fn selected_text(&self) -> String {
        let mut buf = vec![0u8; 4096];
        // SAFETY: valid handle and exclusive output buffer
        let n = unsafe { nakar_term_selected_text(self.handle, buf.as_mut_ptr(), buf.len()) } as usize;
        let buf = self.copy_retry(2, buf, n);
        String::from_utf8_lossy(&buf).into_owned()
    }
    /// `dir`: 0=start from bottom match, -1=prev, +1=next.
    pub fn search(&self, needle: &str, dir: i8) -> TermSearch {
        let mut info = [0i64; 6];
        // SAFETY: valid handle, valid slices
        unsafe { nakar_term_search(self.handle, needle.as_ptr(), needle.len(), dir, info.as_mut_ptr(), info.len()) };
        TermSearch { total: info[0].max(0) as usize, current: info[1].max(0) as usize, abs_row: info[2].max(0) as u64, start_col: info[3].max(0) as u64, end_col: info[5].max(0) as u64 }
    }
    pub fn link_at(&self, vis_row: u64, col: u64) -> Option<TermHitLink> {
        let mut buf = vec![0u8; 1024];
        // SAFETY: valid handle and exclusive output buffer
        let n = unsafe { nakar_term_link_at(self.handle, vis_row, col, buf.as_mut_ptr(), buf.len()) } as usize;
        let buf = self.copy_retry(2, buf, n);
        let mut r = Reader::new(&buf);
        let kind = r.u8()?;
        if kind == 0 { return None; }
        let sc = r.u32()? as usize;
        let mut spans = Vec::with_capacity(sc);
        for _ in 0..sc { spans.push((r.u32()?, r.u32()?, r.u32()?)); }
        let text = r.str()?;
        Some(TermHitLink { is_url: kind == 1, spans, text })
    }
}

impl Drop for Term {
    fn drop(&mut self) {
        // SAFETY: drops the owned Blood handle exactly once
        if self.handle != 0 { unsafe { nakar_term_free(self.handle) }; }
    }
}

fn parse_snapshot(buf: &[u8]) -> Option<TermSnap> {
    let mut r = Reader::new(buf);
    let rows = r.u32()?;
    let cols = r.u32()?;
    let scrollback_len = r.u32()?;
    let viewport_offset = r.u32()?;
    let flags = r.u8()?;
    let cursor_row = r.u32()?;
    let cursor_col = r.u32()?;
    let cursor_shape = r.u8()?;
    let top_abs = r.u32()?;
    let selection = if r.u8()? != 0 {
        Some(TermSel { r0: r.u32()?, c0: r.u32()?, r1: r.u32()?, c1: r.u32()?, kind: r.u8()? })
    } else { None };
    let mc = r.u32()? as usize;
    let mut matches = Vec::with_capacity(mc);
    for _ in 0..mc {
        matches.push(TermMatch { row: r.u32()?, c0: r.u32()?, c1: r.u32()?, active: r.u8()? != 0 });
    }
    let rc = r.u32()? as usize;
    let mut lines = Vec::with_capacity(rc);
    for _ in 0..rc {
        let wrapped = r.u8()? != 0;
        let bc = r.u32()? as usize;
        let mut bg = Vec::with_capacity(bc);
        for _ in 0..bc { bg.push(TermBg { c0: r.u32()?, c1: r.u32()?, rgb: r.color()? }); }
        let unc = r.u32()? as usize;
        let mut runs = Vec::with_capacity(unc);
        for _ in 0..unc {
            let c0 = r.u32()?;
            let c1 = r.u32()?;
            let pinned = r.u8()? != 0;
            let attrs = r.u16()?;
            let underline = r.u8()?;
            let fg = r.color()?;
            let rbg = r.color()?;
            let text = r.str()?;
            runs.push(TermRun { c0, c1, pinned, attrs, underline, fg, bg: rbg, text });
        }
        let lc = r.u32()? as usize;
        for _ in 0..lc {
            let _ = (r.u32()?, r.u32()?, r.str()?);
        }
        lines.push(TermRow { wrapped, bg, runs });
    }
    Some(TermSnap {
        rows, cols, scrollback_len, viewport_offset,
        alt_screen: flags & 1 != 0,
        mouse_tracking: flags & 2 != 0,
        bracketed_paste: flags & 4 != 0,
        app_cursor: flags & 8 != 0,
        cursor_visible: flags & 16 != 0,
        cursor_scrolled_away: flags & 32 != 0,
        cursor_row, cursor_col, cursor_shape, top_abs, selection, matches, lines,
    })
}

pub fn pane_layout(nodes: &[i32], children: &[i32], weights: &[f64], root: usize, leaf_count: usize) -> (Vec<[f64; 4]>, Vec<PaneDivider>) {
    let mut rects = vec![0.0f64; leaf_count * 4];
    let mut divs = vec![0.0f64; leaf_count.max(1) * 8];
    // SAFETY: each pointer goes with its own length and output slices are exclusive
    let nd = unsafe {
        nakar_pane_layout(
            nodes.as_ptr(), nodes.len(), children.as_ptr(), children.len(), weights.as_ptr(), weights.len(),
            root as u64, rects.as_mut_ptr(), rects.len(), divs.as_mut_ptr(), divs.len(),
        )
    } as usize;
    let out_rects = rects.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
    let out_divs = divs.chunks_exact(8).take(nd).map(|c| PaneDivider {
        node: c[0] as usize, child_i: c[1] as usize, up: c[2] > 0.5, x: c[3], y: c[4], long: c[5], from: c[6], to: c[7],
    }).collect();
    (out_rects, out_divs)
}

pub fn pane_clamp(pos: f64, from: f64, to: f64) -> f64 {
    // SAFETY: only numbers
    unsafe { nakar_pane_clamp(pos, from, to) }
}

/// Computes `(scale, draw_x, draw_y, draw_w, draw_h)` to fit an image inside a padded box.
pub fn cap_fit(box_w: f32, box_h: f32, img_w: u32, img_h: u32, pad: f32, max_scale: f32) -> (f32, f32, f32, f32, f32) {
    let mut out = [0.0f64; 5];
    // SAFETY: exclusive fixed-size output slice
    unsafe { nakar_cap_fit(box_w as f64, box_h as f64, img_w as f64, img_h as f64, pad as f64, max_scale as f64, out.as_mut_ptr(), out.len()) };
    (out[0] as f32, out[1] as f32, out[2] as f32, out[3] as f32, out[4] as f32)
}

/// Clamps drag endpoint `(ix, iy)` inside the image and optionally constrains to a square.
/// Returns normalized `[x, y, w, h]`.
pub fn cap_constrain(sx: f32, sy: f32, ix: f32, iy: f32, img_w: u32, img_h: u32, square: bool) -> [f32; 4] {
    let mut out = [0.0f64; 4];
    // SAFETY: exclusive fixed-size output slice
    unsafe { nakar_cap_constrain(sx as f64, sy as f64, ix as f64, iy as f64, img_w as f64, img_h as f64, u8::from(square), out.as_mut_ptr(), out.len()) };
    [out[0] as f32, out[1] as f32, out[2] as f32, out[3] as f32]
}

/// Returns `(shaft_end, triangle_head)` for an arrow matching `rust/desktop/src/annotate.rs`.
pub fn cap_arrow_geom(x1: f32, y1: f32, x2: f32, y2: f32, width: f32) -> Option<([f32; 2], [[f32; 2]; 3])> {
    let mut out = [0.0f64; 8];
    // SAFETY: exclusive fixed-size output slice
    let ok = unsafe { nakar_cap_arrow_geom(x1 as f64, y1 as f64, x2 as f64, y2 as f64, width as f64, out.as_mut_ptr(), out.len()) };
    (ok != 0).then(|| (
        [out[0] as f32, out[1] as f32],
        [[out[2] as f32, out[3] as f32], [out[4] as f32, out[5] as f32], [out[6] as f32, out[7] as f32]],
    ))
}

/// Returns the index of the topmost annotation hit at `(x, y)`, if any.
pub fn cap_hit_test(x: f32, y: f32, slack: f32, kinds: &[u8], meta: &[f64], pts: &[f64], pt_spans: &[u32]) -> Option<usize> {
    if kinds.is_empty() { return None; }
    // SAFETY: each slice pointer is paired with its exact length
    let idx = unsafe {
        nakar_cap_hit_test(
            x as f64, y as f64, slack as f64,
            kinds.as_ptr(), kinds.len(),
            meta.as_ptr(), meta.len(),
            pts.as_ptr(), pts.len(),
            pt_spans.as_ptr(), pt_spans.len(),
        )
    };
    (idx >= 0).then_some(idx as usize)
}

/// Rounds and clamps a crop rectangle inside `[0..img_w, 0..img_h]`. Returns `None` if smaller than 8x8.
pub fn cap_clamp_crop(x: f32, y: f32, w: f32, h: f32, img_w: u32, img_h: u32) -> Option<[u32; 4]> {
    let mut out = [0i32; 4];
    // SAFETY: exclusive fixed-size output slice
    let ok = unsafe { nakar_cap_clamp_crop(x as f64, y as f64, w as f64, h as f64, img_w as i32, img_h as i32, out.as_mut_ptr(), out.len()) };
    (ok != 0).then_some([out[0] as u32, out[1] as u32, out[2] as u32, out[3] as u32])
}

/// Computes `(cols, card_w, thumb_h, card_h, shown)` for a responsive Themes piece grid.
pub fn themes_grid(avail_w: f32, list_len: usize, max_rows: usize, has_add: bool) -> (usize, f32, f32, f32, usize) {
    let mut out = [0.0f64; 5];
    // SAFETY: exclusive fixed-size output slice
    unsafe { nakar_themes_grid(avail_w as f64, list_len as u32, max_rows as u32, u8::from(has_add), out.as_mut_ptr(), out.len()) };
    (out[0] as usize, out[1] as f32, out[2] as f32, out[3] as f32, out[4] as usize)
}

/// Computes scaled lock-screen geometry: `[k, clock_x, clock_y, clock_w, clock_px, date_px, card_x, card_y, card_w, card_h, side]`.
pub fn themes_lock_layout(w: f32, h: f32, place: u8, big: f32, stack: bool) -> [f32; 11] {
    let mut out = [0.0f64; 11];
    // SAFETY: exclusive fixed-size output slice
    unsafe { nakar_themes_lock_layout(w as f64, h as f64, place, big as f64, u8::from(stack), out.as_mut_ptr(), out.len()) };
    out.map(|v| v as f32)
}

/// Accent-folded ranked search over `name\tauthor\tabout\tskip` lines.
pub fn themes_search(query: &str, lines: &str, most: usize) -> Vec<usize> {
    let mut out = vec![0u32; most];
    // SAFETY: each pointer goes with its exact length
    let n = unsafe { nakar_themes_search(query.as_ptr(), query.len(), lines.as_ptr(), lines.len(), out.as_mut_ptr(), out.len()) };
    out.truncate((n as usize).min(most));
    out.into_iter().map(|i| i as usize).collect()
}

/// Extracts a clean display name from a photo path (max 40 UTF-8 bytes).
pub fn themes_stem_name(path: &str) -> String {
    let mut out = vec![0u8; 48];
    // SAFETY: each pointer goes with its exact length
    let n = unsafe { nakar_themes_stem_name(path.as_ptr(), path.len(), out.as_mut_ptr(), out.len()) };
    out.truncate((n as usize).min(out.len()));
    String::from_utf8_lossy(&out).into_owned()
}

/// Formats milliseconds as `m:ss` or `h:mm:ss`.
pub fn music_clock(ms: i64) -> String {
    let mut out = [0u8; 32];
    // SAFETY: exclusive fixed-size output slice
    let n = unsafe { nakar_music_clock(ms, out.as_mut_ptr(), out.len()) } as usize;
    String::from_utf8_lossy(&out[..n.min(out.len())]).into_owned()
}

/// Finds the active synced lyric index for `pos_ms` with `lead_ms` anticipation.
pub fn music_active_lyric(times_ms: &[i64], pos_ms: i64, lead_ms: i64) -> Option<usize> {
    if times_ms.is_empty() { return None; }
    // SAFETY: valid slice pointer and length
    let idx = unsafe { nakar_music_active_lyric(times_ms.as_ptr(), times_ms.len(), pos_ms, lead_ms) };
    (idx >= 0).then_some(idx as usize)
}

/// Finds the active chapter index for `pos_ms`.
pub fn music_active_chapter(starts_ms: &[i64], pos_ms: i64) -> Option<usize> {
    if starts_ms.is_empty() { return None; }
    // SAFETY: valid slice pointer and length
    let idx = unsafe { nakar_music_active_chapter(starts_ms.as_ptr(), starts_ms.len(), pos_ms) };
    (idx >= 0).then_some(idx as usize)
}

/// Returns the 10-band dB equalizer profile for a built-in preset name.
pub fn music_eq_preset(id: &str) -> Option<[f64; 10]> {
    let pid = match id {
        "flat" => 0,
        "rock" => 1,
        "pop" => 2,
        "jazz" => 3,
        "classical" => 4,
        "electronic" => 5,
        "voice" | "voices" | "podcast" => 6,
        "bass" => 7,
        "soft" | "night" => 8,
        _ => return None,
    };
    let mut out = [0.0f64; 10];
    // SAFETY: exclusive fixed-size output slice
    let ok = unsafe { nakar_music_eq_preset(pid, out.as_mut_ptr(), out.len()) };
    (ok != 0).then_some(out)
}

/// Maps vertical pointer position `y` inside track height `height` to `[-12.0, 12.0]` dB snapped to `0.5` dB.
pub fn music_eq_from_y(y: f32, height: f32) -> f64 {
    // SAFETY: pure numeric call
    unsafe { nakar_music_eq_from_y(y as f64, height as f64) }
}

/// Computes `(cols, card_w, card_h)` for a responsive square-cover card grid.
pub fn music_grid(avail_w: f32, want: f32, least: usize, gap: f32) -> (usize, f32, f32) {
    let mut out = [0.0f64; 3];
    // SAFETY: exclusive fixed-size output slice
    unsafe { nakar_music_grid(avail_w as f64, want as f64, least as u32, gap as f64, out.as_mut_ptr(), out.len()) };
    (out[0] as usize, out[1] as f32, out[2] as f32)
}

/// Picks a deterministic RGB gradient pair for a missing/loading cover art placeholder.
pub fn music_seed_rgb(seed: &str, dark: bool) -> ([u8; 3], [u8; 3]) {
    let mut out = [0u8; 6];
    // SAFETY: valid input slice and exclusive fixed-size output slice
    unsafe { nakar_music_seed_rgb(seed.as_ptr(), seed.len(), u8::from(dark), out.as_mut_ptr(), out.len()) };
    ([out[0], out[1], out[2]], [out[3], out[4], out[5]])
}

/// Cycles repeat mode: `"off"` -> `"all"` -> `"one"` -> `"off"`.
pub fn music_next_repeat(cur: &str) -> &'static str {
    let c = match cur { "all" => 1, "one" => 2, _ => 0 };
    // SAFETY: pure numeric call
    match unsafe { nakar_music_next_repeat(c) } {
        1 => "all",
        2 => "one",
        _ => "off",
    }
}

/// Steps playback rate by `delta`, clamped to `[0.5, 2.5]` and snapped to `0.05`.
pub fn music_step_rate(cur: f64, delta: f64) -> f64 {
    // SAFETY: pure numeric call
    unsafe { nakar_music_step_rate(cur, delta) }
}

/// Deterministic Fisher-Yates shuffle of `0..n`, optionally pinning `keep` at index 0.
pub fn player_shuffle_indices(n: usize, keep: Option<usize>, seed: u64) -> Vec<usize> {
    let mut out = vec![0u32; n];
    let k = keep.map_or(-1, |v| v as i64);
    // SAFETY: exclusive output slice paired with its length
    let got = unsafe { nakar_player_shuffle_indices(n as u64, k, seed, out.as_mut_ptr(), out.len()) } as usize;
    out.truncate(got.min(n));
    out.into_iter().map(|i| i as usize).collect()
}

/// Mends a shuffled order against current item IDs, keeping `cur_id` and inserting new items after it.
pub fn player_mend_order(old_order: &[u32], cur_id: u32, cur_items: &[u32], seed: u64) -> Vec<u32> {
    let mut out = vec![0u32; cur_items.len()];
    // SAFETY: each slice pointer is paired with its exact length
    let got = unsafe {
        nakar_player_mend_order(
            old_order.as_ptr(), old_order.len(),
            cur_id,
            cur_items.as_ptr(), cur_items.len(),
            seed,
            out.as_mut_ptr(), out.len(),
        )
    } as usize;
    out.truncate(got.min(cur_items.len()));
    out
}

/// Index permutation of `0..len` after moving item `from` to `to`.
pub fn player_queue_move(len: usize, from: usize, to: usize) -> Vec<usize> {
    let mut out = vec![0u32; len];
    // SAFETY: exclusive output slice paired with its length
    let got = unsafe { nakar_player_queue_move(len as u64, from as u64, to as u64, out.as_mut_ptr(), out.len()) } as usize;
    out.truncate(got.min(len));
    out.into_iter().map(|i| i as usize).collect()
}

/// Steps playback speed along `[0.75, 1.0, 1.25, 1.5, 1.75, 2.0]`.
pub fn player_step_speed(cur: f64, delta: i32, wrap: bool) -> f64 {
    // SAFETY: pure numeric call
    unsafe { nakar_player_step_speed(cur, delta, u8::from(wrap)) }
}

/// Snaps an arbitrary rate to the nearest Player speed preset.
pub fn player_nearest_speed(rate: f64) -> f64 {
    // SAFETY: pure numeric call
    unsafe { nakar_player_nearest_speed(rate) }
}

/// Volume multiplier in `[0.0, 1.0]` during the final 20 s of a sleep timer.
pub fn player_sleep_dim(sleep_at_ms: i64, now_ms: i64) -> f64 {
    // SAFETY: pure numeric call
    unsafe { nakar_player_sleep_dim(sleep_at_ms, now_ms) }
}

/// Remaining minutes on an active sleep timer (0 when off).
pub fn player_sleep_mins(sleep_at_ms: i64, now_ms: i64) -> i64 {
    // SAFETY: pure numeric call
    unsafe { nakar_player_sleep_mins(sleep_at_ms, now_ms) }
}

/// Returns `Some(pos_ms)` when a long track (>= 20 min) should save/resume position.
pub fn player_resume_pos(dur_ms: i64, pos_ms: i64) -> Option<i64> {
    // SAFETY: pure numeric call
    let v = unsafe { nakar_player_resume_pos(dur_ms, pos_ms) };
    (v >= 0).then_some(v)
}

/// Returns `(hours, minutes)` rounded to nearest minute (`(0, 0)` when under 1 minute).
pub fn player_span_hm(total_ms: i64) -> (i64, i64) {
    let mut out = [0i64; 2];
    // SAFETY: exclusive fixed-size output slice
    unsafe { nakar_player_span_hm(total_ms, out.as_mut_ptr(), out.len()) };
    (out[0], out[1])
}

/// Accent-folded multi-word search over `title\thaystack\n` lines, returning ranked line indices.
pub fn player_search(query: &str, lines: &str, most: usize) -> Vec<usize> {
    let mut out = vec![0u32; most];
    // SAFETY: each slice pointer is paired with its exact length
    let n = unsafe { nakar_player_search(query.as_ptr(), query.len(), lines.as_ptr(), lines.len(), out.as_mut_ptr(), out.len()) } as usize;
    out.truncate(n.min(most));
    out.into_iter().map(|i| i as usize).collect()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GalleryRow { pub y: f32, pub h: f32, pub is_cells: bool, pub first: usize, pub count: usize }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GalleryHead { pub x: f32, pub w: f32, pub sec_idx: usize, pub from_item: usize }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GalleryCell { pub item_idx: usize, pub x: f32, pub w: f32 }
#[derive(Debug, Clone, Default)]
pub struct GalleryLayout { pub total_h: f32, pub rows: Vec<GalleryRow>, pub heads: Vec<GalleryHead>, pub cells: Vec<GalleryCell> }

/// Justified photo grid layout with short-section band packing (`by_kind`: 0=year, 1=month, 2=day, 255=undated).
pub fn gallery_grid_layout(aspects: &[f64], room: f64, row_h: f64, zoom: u8, by_kind: u8, sec_starts: &[u32], sec_counts: &[u32]) -> GalleryLayout {
    let n = aspects.len();
    let sec_n = sec_starts.len().min(sec_counts.len());
    let max_rows = (n + sec_n + 4).max(16);
    let max_heads = (sec_n + 4).max(16);
    let max_cells = (n + 4).max(16);
    let mut out_rows = vec![0.0f64; max_rows * 5];
    let mut out_heads = vec![0.0f64; max_heads * 4];
    let mut out_cells = vec![0.0f64; max_cells * 3];
    let mut counts = [0u64; 3];
    // SAFETY: each slice pointer is paired with its exact allocated length
    let total = unsafe {
        nakar_gallery_grid_layout(
            aspects.as_ptr(), n, n as u64, room, row_h, zoom, by_kind,
            sec_starts.as_ptr(), sec_starts.len(),
            sec_counts.as_ptr(), sec_counts.len(),
            sec_n as u64,
            out_rows.as_mut_ptr(), out_rows.len(),
            out_heads.as_mut_ptr(), out_heads.len(),
            out_cells.as_mut_ptr(), out_cells.len(),
            counts.as_mut_ptr(), counts.len(),
        )
    };
    let (rn, hn, cn) = ((counts[0] as usize).min(max_rows), (counts[1] as usize).min(max_heads), (counts[2] as usize).min(max_cells));
    let rows = (0..rn).map(|i| { let o = i * 5; GalleryRow { y: out_rows[o] as f32, h: out_rows[o + 1] as f32, is_cells: out_rows[o + 2] > 0.5, first: out_rows[o + 3] as usize, count: out_rows[o + 4] as usize } }).collect();
    let heads = (0..hn).map(|i| { let o = i * 4; GalleryHead { x: out_heads[o] as f32, w: out_heads[o + 1] as f32, sec_idx: out_heads[o + 2] as usize, from_item: out_heads[o + 3] as usize } }).collect();
    let cells = (0..cn).map(|i| { let o = i * 3; GalleryCell { item_idx: out_cells[o] as usize, x: out_cells[o + 1] as f32, w: out_cells[o + 2] as f32 } }).collect();
    GalleryLayout { total_h: total as f32, rows, heads, cells }
}

pub fn gallery_crop_move(b: [f64; 4], dx: f64, dy: f64) -> [f64; 4] {
    let mut out = [0.0f64; 4];
    // SAFETY: fixed-size slices paired with lengths
    unsafe { nakar_gallery_crop_move(b.as_ptr(), b.len(), dx, dy, out.as_mut_ptr(), out.len()) };
    out
}

pub fn gallery_crop_pull(was: [f64; 4], sx: i32, sy: i32, dx: f64, dy: f64, ratio: f64, canvas_w: f64, canvas_h: f64) -> [f64; 4] {
    let mut out = [0.0f64; 4];
    // SAFETY: fixed-size slices paired with lengths
    unsafe { nakar_gallery_crop_pull(was.as_ptr(), was.len(), sx, sy, dx, dy, ratio, canvas_w, canvas_h, out.as_mut_ptr(), out.len()) };
    out
}

pub fn gallery_crop_turn(crop: [f64; 4], dir: i32) -> [f64; 4] {
    let mut out = [0.0f64; 4];
    // SAFETY: fixed-size slices paired with lengths
    unsafe { nakar_gallery_crop_turn(crop.as_ptr(), crop.len(), dir, out.as_mut_ptr(), out.len()) };
    out
}

pub fn gallery_crop_flip(crop: [f64; 4], vertical: bool) -> [f64; 4] {
    let mut out = [0.0f64; 4];
    // SAFETY: fixed-size slices paired with lengths
    unsafe { nakar_gallery_crop_flip(crop.as_ptr(), crop.len(), u8::from(vertical), out.as_mut_ptr(), out.len()) };
    out
}

pub fn gallery_crop_fit_ratio(ratio: f64, canvas_w: f64, canvas_h: f64) -> [f64; 4] {
    let mut out = [0.0f64; 4];
    // SAFETY: fixed-size output slice
    unsafe { nakar_gallery_crop_fit_ratio(ratio, canvas_w, canvas_h, out.as_mut_ptr(), out.len()) };
    out
}

pub fn gallery_straighten_scale(angle_deg: f64, w: f64, h: f64) -> f64 {
    // SAFETY: pure numeric call
    unsafe { nakar_gallery_straighten_scale(angle_deg, w, h) }
}

pub fn gallery_zoom_point(cur_k: f64, new_k: f64, nat_w: f64, nat_h: f64, view_w: f64, view_h: f64, scroll_x: f64, scroll_y: f64, px: f64, py: f64) -> (f64, f64, f64) {
    let mut out = [0.0f64; 3];
    // SAFETY: fixed-size output slice
    unsafe { nakar_gallery_zoom_point(cur_k, new_k, nat_w, nat_h, view_w, view_h, scroll_x, scroll_y, px, py, out.as_mut_ptr(), out.len()) };
    (out[0], out[1], out[2])
}

pub fn gallery_search(query: &str, lines: &str, favs: &[u8], most: usize) -> Vec<usize> {
    let mut out = vec![0u32; most];
    // SAFETY: each slice pointer is paired with its exact length
    let n = unsafe { nakar_gallery_search(query.as_ptr(), query.len(), lines.as_ptr(), lines.len(), favs.as_ptr(), favs.len(), out.as_mut_ptr(), out.len()) } as usize;
    out.truncate(n.min(most));
    out.into_iter().map(|i| i as usize).collect()
}

pub fn gallery_sub_at(starts: &[i64], ends: &[i64], pos_ms: i64) -> Option<usize> {
    let n = starts.len().min(ends.len()) as u64;
    // SAFETY: slices paired with their exact lengths
    let v = unsafe { nakar_gallery_sub_at(starts.as_ptr(), starts.len(), ends.as_ptr(), ends.len(), n, pos_ms) };
    (v >= 0).then_some(v as usize)
}

pub fn gallery_resume_keep(dur_ms: i64, pos_ms: i64) -> Option<i64> {
    // SAFETY: pure numeric call
    let v = unsafe { nakar_gallery_resume_keep(dur_ms, pos_ms) };
    (v >= 0).then_some(v)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FilesListCols {
    pub name_x: f32,
    pub name_w: f32,
    pub date_x: f32,
    pub date_w: f32,
    pub type_x: f32,
    pub type_w: f32,
    pub size_x: f32,
    pub size_w: f32,
    pub show_date: bool,
    pub show_type: bool,
    pub show_size: bool,
}

pub fn files_natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    // SAFETY: slices paired with their exact lengths
    let v = unsafe { nakar_files_natural_cmp(a.as_ptr(), a.len(), b.as_ptr(), b.len()) };
    v.cmp(&0)
}

pub fn files_kind_of(ext: &str) -> i32 {
    // SAFETY: slice paired with its exact length
    unsafe { nakar_files_kind_of(ext.as_ptr(), ext.len()) }
}

pub fn files_columns_layout(width: f64, want_w: f64, gutter: f64) -> (usize, f32, f32) {
    let mut out = [0.0f64; 3];
    // SAFETY: fixed-size output slice paired with its length
    unsafe { nakar_files_columns_layout(width, want_w, gutter, out.as_mut_ptr(), out.len()) };
    (out[0].max(1.0) as usize, out[1] as f32, out[2] as f32)
}

pub fn files_list_columns(card_w: f64) -> FilesListCols {
    let mut out = [0.0f64; 11];
    // SAFETY: fixed-size output slice paired with its length
    unsafe { nakar_files_list_columns(card_w, out.as_mut_ptr(), out.len()) };
    FilesListCols {
        name_x: out[0] as f32,
        name_w: out[1] as f32,
        date_x: out[2] as f32,
        date_w: out[3] as f32,
        type_x: out[4] as f32,
        type_w: out[5] as f32,
        size_x: out[6] as f32,
        size_w: out[7] as f32,
        show_date: out[8] > 0.5,
        show_type: out[9] > 0.5,
        show_size: out[10] > 0.5,
    }
}

pub fn files_common_prefix(stems: &[&str]) -> String {
    let mut joined = Vec::new();
    for (i, s) in stems.iter().enumerate() {
        if i > 0 { joined.push(0); }
        joined.extend_from_slice(s.as_bytes());
    }
    let mut out = vec![0u8; 512];
    // SAFETY: slices paired with their exact lengths
    let n = unsafe { nakar_files_common_prefix(joined.as_ptr(), joined.len(), stems.len() as i32, out.as_mut_ptr(), out.len()) };
    if n <= 0 { return String::new(); }
    out.truncate((n as usize).min(out.len()));
    String::from_utf8_lossy(&out).into_owned()
}

pub fn files_batch_stem(mode: i32, stem: &str, idx: i32, start_at: i32, total: i32, a: &str, b: &str, match_case: bool) -> String {
    let mut out = vec![0u8; 1024];
    // SAFETY: slices paired with their exact lengths
    let n = unsafe {
        nakar_files_batch_stem(
            mode, stem.as_ptr(), stem.len(), idx, start_at, total,
            a.as_ptr(), a.len(), b.as_ptr(), b.len(),
            i32::from(match_case), out.as_mut_ptr(), out.len(),
        )
    };
    if n <= 0 { return String::new(); }
    out.truncate((n as usize).min(out.len()));
    String::from_utf8_lossy(&out).into_owned()
}

pub fn files_glob_match(pattern: &str, name: &str) -> bool {
    // SAFETY: slices paired with their exact lengths
    unsafe { nakar_files_glob_match(pattern.as_ptr(), pattern.len(), name.as_ptr(), name.len()) != 0 }
}

pub fn files_search_match(query: &str, name: &str) -> bool {
    // SAFETY: slices paired with their exact lengths
    unsafe { nakar_files_search_match(query.as_ptr(), query.len(), name.as_ptr(), name.len()) != 0 }
}

pub fn files_date_band(mtime_ms: i64, day_start_ms: i64, year_start_ms: i64) -> i32 {
    // SAFETY: pure numeric call
    unsafe { nakar_files_date_band(mtime_ms, day_start_ms, year_start_ms) }
}

pub fn files_drop_valid(srcs: &[&str], dest: &str, is_recent: bool, is_starred: bool) -> bool {
    let mut joined = Vec::new();
    for (i, s) in srcs.iter().enumerate() {
        if i > 0 { joined.push(0); }
        joined.extend_from_slice(s.as_bytes());
    }
    // SAFETY: slices paired with their exact lengths
    unsafe {
        nakar_files_drop_valid(
            joined.as_ptr(), joined.len(), dest.as_ptr(), dest.len(),
            i32::from(is_recent), i32::from(is_starred),
        ) != 0
    }
}

pub fn docs_group_of(ext: &str) -> &'static str {
    // SAFETY: slice paired with its exact length
    match unsafe { nakar_docs_group_of(ext.as_ptr(), ext.len()) } {
        0 => "pdf",
        2 => "sheet",
        3 => "slides",
        _ => "text",
    }
}

pub fn docs_date_band(when_ms: i64, day_start_ms: i64) -> i32 {
    // SAFETY: pure numeric call
    unsafe { nakar_docs_date_band(when_ms, day_start_ms) }
}

/// Returns `(format_code, mm_w, mm_h)` where `format_code`: 1=A4, 2=A5, 3=A3, 4=Letter, 5=Legal, 0=custom.
pub fn docs_paper_format(w_pt: f64, h_pt: f64) -> (i32, i32, i32) {
    let mut mm = [0i32; 2];
    // SAFETY: fixed-size output slice paired with its length
    let code = unsafe { nakar_docs_paper_format(w_pt, h_pt, mm.as_mut_ptr(), mm.len()) };
    (code, mm[0], mm[1])
}

pub fn docs_col_letter(col_idx: usize) -> String {
    let mut buf = [0u8; 16];
    // SAFETY: fixed-size output slice paired with its length
    let n = unsafe { nakar_docs_col_letter(col_idx as i32, buf.as_mut_ptr(), buf.len()) };
    if n <= 0 { return String::new(); }
    String::from_utf8_lossy(&buf[..(n as usize).min(buf.len())]).into_owned()
}

pub fn docs_zoom_step(cur_percent: i32, dir: i32) -> Option<i32> {
    // SAFETY: pure numeric call
    let v = unsafe { nakar_docs_zoom_step(cur_percent, dir) };
    (v > 0).then_some(v)
}

pub fn docs_word_count(text: &str) -> usize {
    // SAFETY: slice paired with its exact length
    unsafe { nakar_docs_word_count(text.as_ptr(), text.len()) }.max(0) as usize
}

pub fn docs_line_col(text: &str, byte_pos: usize) -> (usize, usize) {
    let mut out = [1i32; 2];
    // SAFETY: slices paired with their exact lengths
    unsafe { nakar_docs_line_col(text.as_ptr(), text.len(), byte_pos as i32, out.as_mut_ptr(), out.len()) };
    (out[0].max(1) as usize, out[1].max(1) as usize)
}

/// Returns `None` when Enter should remove an empty bullet line, or `Some(prefix)` to insert after `\n`.
pub fn docs_smart_newline(line: &str, prose: bool) -> Option<String> {
    let mut buf = vec![0u8; (line.len() + 32).max(64)];
    // SAFETY: slices paired with their exact lengths
    let n = unsafe { nakar_docs_smart_newline(line.as_ptr(), line.len(), i32::from(prose), buf.as_mut_ptr(), buf.len()) };
    if n < 0 { return None; }
    buf.truncate((n as usize).min(buf.len()));
    Some(String::from_utf8_lossy(&buf).into_owned())
}

pub fn docs_straight_point(ax: f64, ay: f64, qx: f64, qy: f64, is_line: bool) -> (f64, f64) {
    let mut out = [0.0f64; 2];
    // SAFETY: fixed-size output slice paired with its length
    unsafe { nakar_docs_straight_point(ax, ay, qx, qy, i32::from(is_line), out.as_mut_ptr(), out.len()) };
    (out[0], out[1])
}

/// Accent-folded case-insensitive substring search from `start_byte`; returns `Some((byte_start, byte_len))`.
pub fn docs_find_folded(haystack: &str, needle: &str, start_byte: usize) -> Option<(usize, usize)> {
    let mut out = [0i32; 2];
    // SAFETY: slices paired with their exact lengths
    let ok = unsafe {
        nakar_docs_find_folded(
            haystack.as_ptr(), haystack.len(),
            needle.as_ptr(), needle.len(),
            start_byte as i32,
            out.as_mut_ptr(), out.len(),
        )
    };
    (ok != 0).then_some((out[0].max(0) as usize, out[1].max(0) as usize))
}

// ---- Packages pure logic (blood/nakar/packages.blood) ----

pub fn pkgs_is_archive_name(name: &str) -> bool {
    // SAFETY: slice paired with its exact length
    unsafe { nakar_pkgs_is_archive_name(name.as_ptr(), name.len()) != 0 }
}

pub fn pkgs_archive_stem(name: &str) -> &str {
    // SAFETY: slice paired with its exact length
    let n = unsafe { nakar_pkgs_archive_stem_len(name.as_ptr(), name.len()) }.max(0) as usize;
    let n = n.min(name.len());
    if name.is_char_boundary(n) { &name[..n] } else { name }
}

pub fn pkgs_clean_name(s: &str) -> String {
    let mut buf = vec![0u8; s.len().max(1)];
    // SAFETY: slices paired with their exact lengths
    let n = unsafe { nakar_pkgs_clean_name(s.as_ptr(), s.len(), buf.as_mut_ptr(), buf.len()) }.max(0) as usize;
    buf.truncate(n.min(buf.len()));
    String::from_utf8_lossy(&buf).into_owned()
}

pub fn pkgs_next_copy_name(file: &str, fmt: &str) -> String {
    let mut buf = vec![0u8; file.len() + fmt.len() + 32];
    // SAFETY: slices paired with their exact lengths
    let n = unsafe {
        nakar_pkgs_next_copy_name(file.as_ptr(), file.len(), fmt.as_ptr(), fmt.len(), buf.as_mut_ptr(), buf.len())
    }.max(0) as usize;
    buf.truncate(n.min(buf.len()));
    String::from_utf8_lossy(&buf).into_owned()
}

pub fn pkgs_savings_pct(uncompressed: u64, packed: u64) -> i32 {
    // SAFETY: pure numeric arguments
    unsafe { nakar_pkgs_savings_pct(uncompressed, packed) }
}

pub fn pkgs_ratio(uncompressed: u64, packed: u64) -> f32 {
    // SAFETY: pure numeric arguments
    let bps = unsafe { nakar_pkgs_ratio_bps(uncompressed, packed) }.clamp(0, 10000);
    bps as f32 / 10000.0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PkgsFormatCaps {
    pub can_password: bool,
    pub can_split: bool,
    pub can_level: bool,
    pub is_7z: bool,
    pub is_tar: bool,
}

pub fn pkgs_format_caps(fmt: &str) -> PkgsFormatCaps {
    // SAFETY: slice paired with its exact length
    let bits = unsafe { nakar_pkgs_format_caps(fmt.as_ptr(), fmt.len()) };
    PkgsFormatCaps {
        can_password: (bits & 1) != 0,
        can_split: (bits & 2) != 0,
        can_level: (bits & 4) != 0,
        is_7z: (bits & 8) != 0,
        is_tar: (bits & 16) != 0,
    }
}

pub fn pkgs_jar_hue(seed: &str) -> usize {
    // SAFETY: slice paired with its exact length
    unsafe { nakar_pkgs_jar_hue(seed.as_ptr(), seed.len()) }.clamp(0, 5) as usize
}

// ---- Store pure logic (blood/nakar/store.blood) ----

pub fn store_short_num(n: u64, use_comma: bool) -> String {
    let mut buf = [0u8; 32];
    // SAFETY: fixed-size output buffer paired with its exact length
    let len = unsafe { nakar_store_short_num(n, i32::from(use_comma), buf.as_mut_ptr(), buf.len()) }.max(0) as usize;
    String::from_utf8_lossy(&buf[..len.min(buf.len())]).into_owned()
}

/// Returns `(kind, primary)`: `0` = simple, `1` = compound (`"%1 and others"`), `2` = proprietary.
pub fn store_short_license(lic: &str) -> (i32, String) {
    let mut buf = vec![0u8; lic.len().max(1)];
    let mut olen = [0i32; 1];
    // SAFETY: slices paired with their exact lengths
    let kind = unsafe {
        nakar_store_short_license(lic.as_ptr(), lic.len(), buf.as_mut_ptr(), buf.len(), olen.as_mut_ptr(), olen.len())
    };
    let n = (olen[0].max(0) as usize).min(buf.len());
    (kind, String::from_utf8_lossy(&buf[..n]).into_owned())
}

pub fn store_grid_cols(room: f64, want: f64, least: usize, gutter: f64) -> (usize, f32) {
    let mut out = [1.0f64; 2];
    // SAFETY: fixed-size output array paired with its exact length
    unsafe { nakar_store_grid_cols(room, want, least as i32, gutter, out.as_mut_ptr(), out.len()) };
    (out[0].max(1.0) as usize, out[1] as f32)
}

pub fn store_shot_layout(room: f64, count: usize, gutter: f64) -> (usize, f32, f32) {
    let mut out = [0.0f64; 3];
    // SAFETY: fixed-size output array paired with its exact length
    unsafe { nakar_store_shot_layout(room, count as i32, gutter, out.as_mut_ptr(), out.len()) };
    (out[0].max(0.0) as usize, out[1] as f32, out[2] as f32)
}

pub fn store_eta_parts(secs: i64) -> (i32, i32, i32) {
    let mut out = [0i32; 3];
    // SAFETY: fixed-size output array paired with its exact length
    unsafe { nakar_store_eta_parts(secs, out.as_mut_ptr(), out.len()) };
    (out[0], out[1], out[2])
}

pub fn store_usage_band(last_usage: i64, days_unused: Option<i32>, unused_flag: bool, installed_in: i64) -> i32 {
    // SAFETY: pure numeric arguments
    unsafe { nakar_store_usage_band(last_usage, days_unused.unwrap_or(-1), i32::from(unused_flag), installed_in) }
}

pub fn store_icon_hue(seed: &str) -> usize {
    // SAFETY: slice paired with its exact length
    unsafe { nakar_store_icon_hue(seed.as_ptr(), seed.len()) }.clamp(0, 5) as usize
}

// ---- Installer pure logic (blood/nakar/installer.blood) ----

pub fn installer_login_name(raw: &str) -> String {
    let mut buf = [0u8; 32];
    // SAFETY: slices paired with their exact lengths
    let n = unsafe { nakar_installer_login_name(raw.as_ptr(), raw.len(), buf.as_mut_ptr(), buf.len()) }.max(0) as usize;
    String::from_utf8_lossy(&buf[..n.min(buf.len())]).into_owned()
}

pub fn installer_host_valid(host: &str) -> bool {
    // SAFETY: slice paired with its exact length
    unsafe { nakar_installer_host_valid(host.as_ptr(), host.len()) != 0 }
}

pub fn installer_locale_pick(tongue: &str, country: &str, fallback_country: &str, formats_csv: &str) -> String {
    let mut buf = [0u8; 32];
    // SAFETY: slices paired with their exact lengths
    let n = unsafe {
        nakar_installer_locale_pick(
            tongue.as_ptr(), tongue.len(),
            country.as_ptr(), country.len(),
            fallback_country.as_ptr(), fallback_country.len(),
            formats_csv.as_ptr(), formats_csv.len(),
            buf.as_mut_ptr(), buf.len(),
        )
    }.max(0) as usize;
    String::from_utf8_lossy(&buf[..n.min(buf.len())]).into_owned()
}

pub fn installer_share_least_mib(use_kind: i32) -> i64 {
    // SAFETY: pure numeric argument
    unsafe { nakar_installer_share_least_mib(use_kind) }
}

pub fn installer_share_want_mib(use_kind: i32, free_mib: i64, has_home: bool) -> i64 {
    // SAFETY: pure numeric arguments
    unsafe { nakar_installer_share_want_mib(use_kind, free_mib, i32::from(has_home)) }
}

pub fn installer_strip_widths(sizes_mib: &[i64], total_w: f64, gap: f64, min_w: f64) -> Vec<f32> {
    if sizes_mib.is_empty() { return Vec::new(); }
    let mut out = vec![0.0f64; sizes_mib.len()];
    // SAFETY: slices paired with their exact lengths
    let n = unsafe {
        nakar_installer_strip_widths(sizes_mib.as_ptr(), sizes_mib.len(), total_w, gap, min_w, out.as_mut_ptr(), out.len())
    }.max(0) as usize;
    out.into_iter().take(n).map(|v| v as f32).collect()
}

pub fn installer_eta_minutes(done: f64, spent_secs: f64, active_stage: bool) -> i32 {
    // SAFETY: pure numeric arguments
    unsafe { nakar_installer_eta_minutes(done, spent_secs, i32::from(active_stage)) }
}

#[cfg(test)]
mod tests {
    #[test]
    fn blood_answers() {
        assert_eq!(super::find("borrosa", "Luz\t\tnoche\nEscala\t\tpantalla borrosa\n", 4), [1]);
        assert_eq!(super::ini(b"[Formats]\nuse24h=false\n", "Formats", "use24h").as_deref(), Some("false"));
        assert_eq!(super::ini(b"[Formats]\n", "Formats", "use24h"), None);
        let (mut keeps, mut out) = ([0.0; 64], [[0.0; 4]; 12]);
        assert!(super::nako(&mut keeps, 2, 0, [0.0; 2], 0.016, &mut out) && out[2][0] < 0.0 && out[2][2] > 0.0);
        assert_eq!(super::pad_press("12+3", 2, "×", false), ("12×+3".into(), 4));
        assert_eq!(super::pad_press("25", 2, "7", true), ("7".into(), 1));
        assert!(super::pad_tidy("3*1.5", true) == "3×1,5" && super::pad_waits("8×", 3) && !super::pad_waits("8", 1));
        assert_eq!((super::span(754_000), super::exact(62_345, true)), ("12:34".into(), "1:02,3".into()));
        assert_eq!(super::count([10_000, 15_000, 0], 0, 9_000), [10_000, 0, 6_000]);
        assert_eq!(super::laps(&[30, 50, 90]), (vec![30, 20, 40], [20, 40]));
        assert_eq!(super::rank(&[1.0, 9.0, 1.0], &[5.0, 0.0, 7.0], false), [1, 2, 0]);
        assert_eq!(super::trace(&[0.0, 50.0], 100.0, 3), [[0.5, 1.0], [1.0, 0.5]]);
        assert_eq!((super::ceiling(3e6), super::heat(8.0, 1.0, 64.0)), (5_242_880.0, 0.5));
        assert_eq!(super::next_ring(&[5, 15, 25, 35, 45, 55, 65, 75], 0, 0, 9, 9), 15);
        assert_eq!(super::nacre([[9, 8, 7]; 4], 0.5, 2, 2)[..4], [9, 8, 7, 255]);
    }

    #[test]
    fn blood_terminal_round_trips() {
        let t = super::Term::new(8, 48, true);
        t.set_palette([11, 16, 19], [232, 236, 238], [[20, 20, 20]; 16], [255, 177, 153], true);
        let evs = t.feed(b"\x1b]133;C;echo hi\x07\x1b]7;/tmp/work\x07see https://nakar.org/x\r\n\x1b]133;D;0\x07");
        assert!(evs.contains(&super::TermEvent::CmdStart("echo hi".into())));
        assert!(evs.contains(&super::TermEvent::Cwd("/tmp/work".into())));
        assert!(evs.contains(&super::TermEvent::CmdEnd(0)));
        let snap = t.snapshot();
        assert_eq!((snap.rows, snap.cols), (8, 48));
        assert!(snap.lines[0].runs.iter().any(|r| r.text.contains("nakar.org")));
        let hit = t.link_at(0, 6).expect("link detected");
        assert!(hit.is_url && hit.text == "https://nakar.org/x");
        let found = t.search("NAKAR", 0);
        assert_eq!((found.total, found.current), (1, 1));
        assert_eq!(t.selected_text(), "nakar");
        t.resize(8, 12, 120, 120);
        t.resize(8, 48, 480, 120);
        let snap2 = t.snapshot();
        assert!(snap2.lines[0].runs.iter().any(|r| r.text.contains("nakar.org")));
        assert_eq!(t.encode_key(1, 0, 0), b"\r");
        let (rects, divs) = super::pane_layout(&[1, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0], &[1, 2], &[1.0, 1.0], 0, 2);
        assert_eq!(divs.len(), 1);
        assert!((rects[0][2] - 0.5).abs() < 1e-6 && (rects[1][0] - 0.5).abs() < 1e-6);
        assert_eq!(super::pane_clamp(-1.0, 0.0, 1.0), 0.15);
    }

    #[test]
    fn blood_capture_round_trips() {
        let (scale, dx, dy, dw, dh) = super::cap_fit(672.0, 432.0, 640, 400, 16.0, 2.5);
        assert_eq!((scale, dx, dy, dw, dh), (1.0, 16.0, 16.0, 640.0, 400.0));
        assert_eq!(super::cap_constrain(100.0, 100.0, 220.0, 160.0, 300, 200, true), [100.0, 100.0, 60.0, 60.0]);
        assert!(super::cap_arrow_geom(0.0, 0.0, 1.0, 0.0, 4.0).is_none());
        let (shaft, tri) = super::cap_arrow_geom(0.0, 0.0, 100.0, 0.0, 4.0).unwrap();
        assert!((shaft[0] - 87.4).abs() < 0.01 && tri[0] == [100.0, 0.0]);
        let hit = super::cap_hit_test(50.0, 50.0, 4.0, &[4, 6], &[50.0, 50.0, 30.0, 0.0, 0.0, 40.0, 40.0, 40.0, 40.0, 0.0], &[], &[0, 0, 0, 0]);
        assert_eq!(hit, Some(1));
        assert_eq!(super::cap_clamp_crop(10.0, 10.0, 5.0, 20.0, 640, 400), None);
        assert_eq!(super::cap_clamp_crop(-5.0, 12.6, 50.0, 40.0, 640, 400), Some([0, 13, 45, 40]));
    }

    #[test]
    fn blood_themes_round_trips() {
        assert_eq!(super::themes_grid(1208.0, 10, 2, true), (4, 293.0, 165.0, 213.0, 7));
        let lay = super::themes_lock_layout(700.0, 394.0, 2, 1.0, false);
        assert_eq!(lay[0], 0.5);
        assert!(lay[10] > 0.5 && lay[1] < lay[6]);
        let found = super::themes_search("nina", "Sol\tAna\tniña\t0\nNiña\tLuis\tOtro\t0\n", 8);
        assert_eq!(found, [1, 0]);
        assert_eq!(super::themes_stem_name("/a/b/my--cool_photo.png"), "my cool photo");
    }

    #[test]
    fn blood_music_round_trips() {
        assert_eq!(super::music_clock(-1), "0:00");
        assert_eq!(super::music_clock(185_000), "3:05");
        assert_eq!(super::music_clock(3_725_000), "1:02:05");
        assert_eq!(super::music_active_lyric(&[0, 1200, 2400], 1020, 180), Some(1));
        assert_eq!(super::music_active_chapter(&[60_000, 240_000], 10_000), None);
        assert_eq!(super::music_eq_preset("rock").unwrap()[0], 4.5);
        assert_eq!(super::music_eq_preset("missing"), None);
        assert_eq!(super::music_eq_from_y(25.0, 100.0), 6.0);
        assert_eq!(super::music_grid(1000.0, 186.0, 2, 12.0), (5, 190.0, 236.0));
        let (a, b) = super::music_seed_rgb("Sol", true);
        let (c, _) = super::music_seed_rgb("Sol", false);
        assert!(a != b && a[0] < c[0]);
        assert_eq!(super::music_next_repeat("off"), "all");
        assert_eq!(super::music_next_repeat("all"), "one");
        assert_eq!(super::music_next_repeat("one"), "off");
        assert_eq!(super::music_step_rate(1.0, 0.25), 1.25);
    }

    #[test]
    fn blood_player_round_trips() {
        let shuf = super::player_shuffle_indices(5, Some(2), 77);
        assert_eq!(shuf.len(), 5);
        assert_eq!(shuf[0], 2);
        let mend = super::player_mend_order(&[10, 20, 30], 20, &[10, 20, 40], 11);
        assert_eq!(mend[0], 10);
        assert_eq!(mend[1], 20);
        assert_eq!(mend[2], 40);
        assert_eq!(super::player_queue_move(4, 0, 2), [1, 2, 0, 3]);
        assert_eq!(super::player_step_speed(2.0, 1, true), 0.75);
        assert_eq!(super::player_step_speed(2.0, 1, false), 2.0);
        assert_eq!(super::player_nearest_speed(1.38), 1.5);
        assert_eq!(super::player_sleep_dim(20_000, 10_000), 0.5);
        assert_eq!(super::player_sleep_mins(60_001, 0), 2);
        assert_eq!(super::player_resume_pos(1_500_000, 300_000), Some(300_000));
        assert_eq!(super::player_resume_pos(300_000, 120_000), None);
        assert_eq!(super::player_span_hm(5_400_000), (1, 30));
        let lines = "Alba\tAlba Marina\nDársena\tDársena Teo\nLa Dársena\tLa Dársena Teo\n";
        assert_eq!(super::player_search("darsena", lines, 8), [1, 2]);
    }

    #[test]
    fn blood_gallery_round_trips() {
        let lay = super::gallery_grid_layout(&[1.0, 1.5, 0.75, 1.0], 900.0, 190.0, 2, 1, &[0, 1], &[1, 3]);
        assert!(lay.total_h > 190.0 && lay.heads.len() == 2 && lay.cells.len() == 4);
        let turned = super::gallery_crop_turn([0.1, 0.2, 0.5, 0.4], 1);
        let back = super::gallery_crop_turn(turned, -1);
        assert!((back[0] - 0.1).abs() < 1e-6 && (back[1] - 0.2).abs() < 1e-6);
        let sq = super::gallery_crop_fit_ratio(1.0, 1600.0, 800.0);
        assert!((sq[2] - 0.5).abs() < 1e-6);
        assert!(super::gallery_straighten_scale(10.0, 1600.0, 900.0) > 1.25);
        assert_eq!(super::gallery_crop_move([0.1, 0.2, 0.5, 0.4], 0.9, -1.0), [0.5, 0.0, 0.5, 0.4]);
        let pulled = super::gallery_crop_pull([0.1, 0.2, 0.5, 0.4], -1, -1, 0.1, 0.1, 0.0, 1000.0, 1000.0);
        assert!((pulled[0] - 0.2).abs() < 1e-6);
        let flipped = super::gallery_crop_flip([0.1, 0.2, 0.5, 0.4], false);
        assert!((flipped[0] - 0.4).abs() < 1e-6);
        let (nk, sx, sy) = super::gallery_zoom_point(1.0, 2.0, 1000.0, 800.0, 800.0, 600.0, 100.0, 100.0, 400.0, 300.0);
        assert_eq!(nk, 2.0);
        assert!(sx > 590.0 && sy > 490.0);
        let lines = "playa.jpg Pictures/Playa enero 2026\nperro.jpg Pictures/Perros marzo 2025\n";
        assert_eq!(super::gallery_search("playas de enero", lines, &[0, 1], 8), [0]);
        assert_eq!(super::gallery_search("favorita", lines, &[0, 1], 8), [1]);
        assert_eq!(super::gallery_sub_at(&[0, 5000], &[4000, 9000], 6000), Some(1));
        assert_eq!(super::gallery_sub_at(&[0, 5000], &[4000, 9000], 4500), None);
        assert_eq!(super::gallery_resume_keep(600_000, 90_000), Some(90_000));
        assert_eq!(super::gallery_resume_keep(200_000, 90_000), None);
    }

    #[test]
    fn blood_files_round_trips() {
        assert_eq!(super::files_natural_cmp("photo 2", "photo 10"), std::cmp::Ordering::Less);
        assert_eq!(super::files_natural_cmp("árbol", "barco"), std::cmp::Ordering::Less);
        assert_eq!(super::files_kind_of("JPG"), 1);
        assert_eq!(super::files_kind_of("mkv"), 2);
        assert_eq!(super::files_kind_of("rs"), 5);
        assert_eq!(super::files_kind_of("zip"), 6);
        assert_eq!(super::files_kind_of("xyz"), 8);
        assert_eq!(super::files_columns_layout(800.0, 160.0, 12.0).0, 4);
        let cols = super::files_list_columns(900.0);
        assert!(cols.show_date && cols.show_type && cols.show_size);
        let narrow = super::files_list_columns(300.0);
        assert!(!narrow.show_date && !narrow.show_type && !narrow.show_size);
        assert_eq!(super::files_common_prefix(&["IMG_2041", "IMG_2042"]), "IMG");
        assert_eq!(super::files_batch_stem(0, "x", 0, 1, 12, "Trip #", "", false), "Trip 01");
        assert_eq!(super::files_batch_stem(1, "Hello World", 0, 1, 1, "hello", "Hi", false), "Hi World");
        assert_eq!(super::files_batch_stem(2, "doc", 0, 1, 1, "pre_", "_v2", false), "pre_doc_v2");
        assert!(super::files_glob_match("*.PNG", "a.png"));
        assert!(!super::files_glob_match("*.jpg", "a.png"));
        assert!(super::files_search_match("cancion", "Mi Canción.mp3"));
        let day = 1_767_000_000_000i64;
        assert_eq!(super::files_date_band(day + 100, day, day - 100 * 86_400_000), 0);
        assert_eq!(super::files_date_band(day - 100, day, day - 100 * 86_400_000), 1);
        assert!(!super::files_drop_valid(&["/a/dir"], "/a/dir/sub", false, false));
        assert!(super::files_drop_valid(&["/a/f.txt"], "/b", false, false));
    }

    #[test]
    fn blood_documents_round_trips() {
        assert_eq!(super::docs_group_of("PDF"), "pdf");
        assert_eq!(super::docs_group_of("xlsx"), "sheet");
        assert_eq!(super::docs_group_of("pptx"), "slides");
        assert_eq!(super::docs_group_of("md"), "text");
        let day = 1_767_000_000_000i64;
        assert_eq!(super::docs_date_band(day + 10, day), 0);
        assert_eq!(super::docs_date_band(day - 10, day), 1);
        assert_eq!(super::docs_paper_format(595.0, 842.0), (1, 210, 297));
        assert_eq!(super::docs_col_letter(0), "A");
        assert_eq!(super::docs_col_letter(26), "AA");
        assert_eq!(super::docs_zoom_step(100, 1), Some(110));
        assert_eq!(super::docs_zoom_step(600, 1), None);
        assert_eq!(super::docs_word_count("Café molido\n- Pan\n- Tomates"), 4);
        assert_eq!(super::docs_line_col("uno\ncafé\ndos", 9), (2, 5));
        assert_eq!(super::docs_smart_newline("  - Pan", true).as_deref(), Some("  - "));
        assert_eq!(super::docs_smart_newline("  - ", true), None);
        assert_eq!(super::docs_smart_newline("2. Comprar", true).as_deref(), Some("3. "));
        assert_eq!(super::docs_straight_point(10.0, 10.0, 50.0, 30.0, false), (50.0, 50.0));
        let hay = "El café de la Bahía";
        let hit = super::docs_find_folded(hay, "bahia", 0);
        assert_eq!(hit, Some((15, 6)));
        assert_eq!(&hay[15..21], "Bahía");
    }

    #[test]
    fn blood_packages_round_trips() {
        assert!(super::pkgs_is_archive_name("viaje.zip"));
        assert!(super::pkgs_is_archive_name("linux.tar.gz"));
        assert!(super::pkgs_is_archive_name("partes.zip.001"));
        assert!(!super::pkgs_is_archive_name("notas.txt"));
        assert_eq!(super::pkgs_archive_stem("linux.tar.gz"), "linux");
        assert_eq!(super::pkgs_archive_stem("partes.zip.001"), "partes");
        assert_eq!(super::pkgs_clean_name("  mi/carpeta  "), "mi-carpeta");
        assert_eq!(super::pkgs_next_copy_name("/tmp/viaje.zip", "zip"), "/tmp/viaje (2).zip");
        assert_eq!(super::pkgs_next_copy_name("/tmp/viaje (2).zip", "zip"), "/tmp/viaje (3).zip");
        assert_eq!(super::pkgs_savings_pct(1000, 400), 60);
        assert!((super::pkgs_ratio(1000, 400) - 0.4).abs() < 1e-4);
        let z7 = super::pkgs_format_caps("7z");
        assert!(z7.can_password && z7.can_split && z7.can_level && z7.is_7z && !z7.is_tar);
        let tar = super::pkgs_format_caps("tar");
        assert!(!tar.can_password && !tar.can_level && tar.is_tar);
        assert!(super::pkgs_jar_hue("viaje") < 6);
    }

    #[test]
    fn blood_store_round_trips() {
        assert_eq!(super::store_short_num(1_540_000, false), "1.5M");
        assert_eq!(super::store_short_num(1_540_000, true), "1,5M");
        assert_eq!(super::store_short_num(12_400, false), "12K");
        assert_eq!(super::store_short_license("LicenseRef-proprietary").0, 2);
        assert_eq!(super::store_short_license("(GPL-3.0+) AND MIT"), (1, "GPL-3.0+".into()));
        assert_eq!(super::store_grid_cols(1020.0, 330.0, 1, 12.0), (3, 332.0));
        let (fit, tw, th) = super::store_shot_layout(980.0, 2, 12.0);
        assert!(fit == 2 && tw > 480.0 && th > 270.0);
        assert_eq!(super::store_eta_parts(135), (3, 2, 15));
        assert_eq!(super::store_usage_band(100, Some(0), false, 50), 0);
        assert_eq!(super::store_usage_band(0, Some(40), true, 50), 4);
        assert!(super::store_icon_hue("org.gimp.GIMP") < 6);
    }

    #[test]
    fn blood_installer_round_trips() {
        assert_eq!(super::installer_login_name("Ángel Ruiz"), "angel");
        assert_eq!(super::installer_login_name("root"), "root1");
        assert_eq!(super::installer_login_name("123Ana"), "ana");
        assert!(super::installer_host_valid("nakaros"));
        assert!(!super::installer_host_valid("-bad"));
        assert_eq!(super::installer_locale_pick("es", "PE", "ES", "en_US,es_ES,es_PE,fr_FR"), "es_PE");
        assert_eq!(super::installer_locale_pick("es", "ZZ", "ES", "en_US,es_ES,fr_FR"), "es_ES");
        assert_eq!(super::installer_share_least_mib(2), 256);
        assert_eq!(super::installer_share_want_mib(0, 200_000, false), 80_000);
        let ws = super::installer_strip_widths(&[512, 100_000, 100_000], 800.0, 6.0, 58.0);
        assert_eq!(ws.len(), 3);
        assert!((ws[0] - 58.0).abs() < 0.01 && ws[1] > 350.0);
        assert_eq!(super::installer_eta_minutes(0.5, 120.0, true), 2);
        assert_eq!(super::installer_eta_minutes(0.1, 40.0, true), -1);
    }
}
