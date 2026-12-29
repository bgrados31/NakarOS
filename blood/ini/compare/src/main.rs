//! The functions of rust/settings/src/config.rs, as they are, against the ones of ini.blood: the same answers, and how long they take.
use std::{hint::black_box, time::Instant};
fn trim_ascii(b: &[u8]) -> &[u8] {
    let start = b
        .iter()
        .position(|c| !c.is_ascii_whitespace())
        .unwrap_or(b.len());
    let end = b
        .iter()
        .rposition(|c| !c.is_ascii_whitespace())
        .map_or(start, |i| i + 1);
    &b[start..end]
}

/// Reads a key from an INI section (`[Section]` or `[A][B]`) operating on bytes.
fn rust_get(data: &[u8], section: &str, key: &str) -> Option<String> {
    let target = format!("[{section}]");
    let target_b = target.as_bytes();
    let key_b = key.as_bytes();
    let mut in_sec = false;
    for raw in data.split(|&b| b == b'\n') {
        let line = trim_ascii(raw.strip_suffix(b"\r").unwrap_or(raw));
        if line.starts_with(b"[") && line.ends_with(b"]") {
            in_sec = line == target_b;
            continue;
        }
        if in_sec
            && let Some(eq) = line.iter().position(|&b| b == b'=')
            && trim_ascii(&line[..eq]) == key_b
        {
            return Some(String::from_utf8_lossy(trim_ascii(&line[eq + 1..])).into_owned());
        }
    }
    None
}

type Edits<'a> = [(&'a str, &'a str, Option<String>)];
fn rust_patch(orig: &[u8], edits: &Edits) -> Vec<u8> {
    let mut lines: Vec<Vec<u8>> = if orig.is_empty() {
        Vec::new()
    } else {
        let stripped = orig.strip_suffix(b"\n").unwrap_or(&orig);
        stripped
            .split(|&b| b == b'\n')
            .map(|l| l.strip_suffix(b"\r").unwrap_or(l).to_vec())
            .collect()
    };

    for (section, key, val) in edits {
        let header = format!("[{section}]");
        let header_b = header.as_bytes();
        let key_b = key.as_bytes();
        let mut sec_start: Option<usize> = None;
        let mut sec_end: usize = lines.len();
        let mut key_line: Option<usize> = None;
        let mut in_sec = false;

        for (i, raw) in lines.iter().enumerate() {
            let t = trim_ascii(raw);
            if t.starts_with(b"[") && t.ends_with(b"]") {
                if in_sec {
                    sec_end = i;
                    break;
                }
                if t == header_b {
                    in_sec = true;
                    sec_start = Some(i);
                }
                continue;
            }
            if in_sec
                && let Some(eq) = t.iter().position(|&b| b == b'=')
                && trim_ascii(&t[..eq]) == key_b
            {
                key_line = Some(i);
            }
        }

        match (val, key_line, sec_start) {
            (Some(v), Some(idx), _) => {
                lines[idx] = format!("{key}={v}").into_bytes();
            }
            (Some(v), None, Some(_)) => {
                let mut pos = sec_end;
                while pos > 0 && trim_ascii(&lines[pos - 1]).is_empty() {
                    pos -= 1;
                }
                lines.insert(pos, format!("{key}={v}").into_bytes());
            }
            (Some(v), None, None) => {
                if !lines.is_empty() && !lines.last().unwrap().is_empty() {
                    lines.push(Vec::new());
                }
                lines.push(header_b.to_vec());
                lines.push(format!("{key}={v}").into_bytes());
            }
            (None, Some(idx), _) => {
                lines.remove(idx);
            }
            (None, None, _) => {}
        }
    }

    let mut out = Vec::with_capacity(orig.len() + 128);
    for (i, l) in lines.iter().enumerate() {
        if i > 0 {
            out.push(b'\n');
        }
        out.extend_from_slice(l);
    }
    if !out.is_empty() {
        out.push(b'\n');
    }
    out
}

unsafe extern "C" {
    fn nakar_ini_get(d: *const u8, dn: usize, h: *const u8, hn: usize, k: *const u8, kn: usize, out: *mut u8, on: usize) -> i64;
    fn nakar_ini_patch(d: *const u8, dn: usize, h: *const u8, hn: usize, k: *const u8, kn: usize, v: *const u8, vn: usize, keep: u8, out: *mut u8, on: usize) -> i64;
}
fn blood_get(d: &[u8], section: &str, key: &str) -> Option<String> {
    let h = format!("[{section}]");
    let mut out = Vec::with_capacity(d.len());
    // SAFETY: each pointer goes with its length, and `out` is as long as the file, which is what the value can take at most
    unsafe {
        let n = nakar_ini_get(d.as_ptr(), d.len(), h.as_ptr(), h.len(), key.as_ptr(), key.len(), out.as_mut_ptr(), d.len());
        if n < 0 { return None; }
        out.set_len(n as usize);
    }
    Some(String::from_utf8_lossy(&out).into_owned())
}
fn blood_patch(orig: &[u8], edits: &Edits) -> Vec<u8> {
    let mut now = orig.to_vec();
    for (section, key, value) in edits {
        let h = format!("[{section}]");
        let v = value.as_deref().unwrap_or("");
        let room = now.len() + h.len() + key.len() + v.len() + 8;
        let mut out = Vec::with_capacity(room);
        // SAFETY: as above, with the room ini.blood asks for
        unsafe {
            let n = nakar_ini_patch(now.as_ptr(), now.len(), h.as_ptr(), h.len(), key.as_ptr(), key.len(), v.as_ptr(), v.len(), value.is_some() as u8, out.as_mut_ptr(), room);
            assert!(n >= 0);
            out.set_len(n as usize);
        }
        now = out;
    }
    now
}

/// The way of ini.blood written in Rust: what is the language, and what is doing it better.
fn rust_again(d: &[u8], section: &str, key: &str, value: &str) -> Vec<u8> {
    let (h, key) = (format!("[{section}]"), key.as_bytes());
    let ends = |from: usize| d[from..].iter().position(|b| *b == b'\n').map_or(d.len(), |n| from + n);
    let (mut at, mut found, mut line, mut room) = (0, false, None, 0);
    while at < d.len() {
        let end = ends(at);
        let t = trim_ascii(&d[at..end]);
        if t.starts_with(b"[") && t.ends_with(b"]") {
            if found { break; }
            found = t == h.as_bytes();
        } else if found && t.iter().position(|b| *b == b'=').is_some_and(|e| trim_ascii(&t[..e]) == key) {
            line = Some(at);
        }
        if found && !t.is_empty() { room = end + 1; }
        at = end + 1;
    }
    let mut out = Vec::with_capacity(d.len() + h.len() + key.len() + value.len() + 8);
    let entry = |out: &mut Vec<u8>| { out.extend(key); out.push(b'='); out.extend(value.as_bytes()); out.push(b'\n'); };
    let add = found && line.is_none();
    at = 0;
    while at < d.len() {
        if add && at == room { entry(&mut out); }
        let end = ends(at);
        if line == Some(at) { entry(&mut out); } else {
            out.extend_from_slice(d[at..end].strip_suffix(b"\r").unwrap_or(&d[at..end]));
            out.push(b'\n');
        }
        at = end + 1;
    }
    if add && room >= d.len() { entry(&mut out); }
    out
}

fn main() {
    let mut seed = 7u64;
    let mut roll = |n: usize| { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed % n as u64) as usize };
    const BITS: &[&[u8]] = &[b"[A]", b"[B]", b"[A][C]", b"x=1", b"y = 2 ", b" x\t=3", b"# note", b"\xff\xfe=\x80", b"", b" ", b"\x0b", b"x", b"=", b"x==", b"[", b"]", b"y=\xc3\xb1\x80"];
    const ENDS: &[&[u8]] = &[b"\n", b"\n", b"\n", b"\r\n", b"\r", b""];
    let (mut same, mut apart) = (0, 0);
    for turn in 0..400_000 {
        let mut d = vec![];
        for _ in 0..roll(9) { d.extend(BITS[roll(BITS.len())]); d.extend(ENDS[roll(ENDS.len())]); }
        // Several changes at once go one after another here, so a stray `\r\r` at the end of a line, which no program writes,
        // would lose one for each, and a file with one empty line would lose it: those are compared with a single change
        let odd = d.windows(2).any(|w| w == b"\r\r") || matches!(&d[..], b"\r" | b"\n" | b"\r\n") || turn % 2 == 0;
        let edits: Vec<_> = (0..1 + if odd { 0 } else { roll(3) }).map(|_| (["A", "B", "A][C", "D"][roll(4)], ["x", "y", "z"][roll(3)], [None, Some(String::new()), Some("ñ 7".into())][roll(3)].clone())).collect();
        let (s, k, _) = &edits[0];
        let (a, b) = (rust_patch(&d, &edits), blood_patch(&d, &edits));
        if a == b && rust_get(&d, s, k) == blood_get(&d, s, k) { same += 1; continue; }
        apart += 1;
        if apart < 6 { println!("{edits:?}\n  file  {}\n  rust  {}\n  blood {}", d.escape_ascii(), a.escape_ascii(), b.escape_ascii()); }
    }
    println!("the same: {same}, different: {apart}");

    let mut d = String::new();
    for i in 0..24 { d += &format!("[Group{i}]\n"); for j in 0..6 { d += &format!("Key{j}=some value {j}\n"); } d.push('\n'); }
    let d = d.as_bytes();
    let edits = [("Group20", "Key3", Some("new".to_owned()))];
    let time = |what: &str, f: &dyn Fn()| {
        let mut best = f64::MAX;
        for _ in 0..30 { let t = Instant::now(); for _ in 0..5000 { f(); } best = best.min(t.elapsed().as_secs_f64() / 5000.0 * 1e6); }
        println!("{what:<16}{best:.2} µs");
    };
    assert_eq!(apart, 0);
    println!("a file of {} bytes", d.len());
    time("read, Rust", &|| { black_box(rust_get(black_box(d), "Group20", "Key3")); });
    time("read, Blood", &|| { black_box(blood_get(black_box(d), "Group20", "Key3")); });
    time("change, Rust", &|| { black_box(rust_patch(black_box(d), &edits)); });
    assert_eq!(rust_again(d, "Group20", "Key3", "new"), rust_patch(d, &edits));
    time("change, Rust 2", &|| { black_box(rust_again(black_box(d), "Group20", "Key3", "new")); });
    time("change, Blood", &|| { black_box(blood_patch(black_box(d), &edits)); });
}
