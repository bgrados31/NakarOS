//! Reading local lyrics (`nakar audio lyrics PATH`).
//!
//! Search order (offline):
//! 1. Same-named `.lrc` file alongside it (UTF-8 with/without BOM or Latin-1).
//! 2. ID3v2 `SYLT` frame (synced).
//! 3. `USLT` (ID3v2), `LYRICS` / `UNSYNCEDLYRICS` (Vorbis), and `©lyr` (MP4).
//!
//! If embedded text has LRC timestamps, it is also returned with timings.

use std::fs;
use std::path::Path;

use lofty::file::TaggedFileExt;
use lofty::tag::ItemKey;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LyricsLine {
    pub t: i64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LyricsResult {
    pub sync: bool,
    pub lines: Vec<LyricsLine>,
}

pub fn main(path: &Path) -> i32 {
    let res = read_lyrics(path);
    if let Ok(json) = serde_json::to_string(&res) {
        println!("{json}");
    } else {
        println!(r#"{{"sync":false,"lines":[]}}"#);
    }
    0
}

/// Reads only embedded lyrics from the file (SYLT, USLT, Vorbis, MP4), ignoring external `.lrc`.
pub fn read_file_embedded_lyrics(path: &Path) -> LyricsResult {
    if let Some(id3) = read_id_3_lyrics(path)
        && !id3.lines.is_empty()
    {
        return id3;
    }
    if let Some(embedded) = read_embedded_lyrics(path) {
        let parsed = parse_lrc_or_text(&embedded);
        if !parsed.lines.is_empty() {
            return parsed;
        }
    }
    LyricsResult {
        sync: false,
        lines: Vec::new(),
    }
}

pub(crate) fn read_lyrics(path: &Path) -> LyricsResult {
    // 1. .lrc file next to the song.
    let lrc = path.with_extension("lrc");
    if lrc.is_file()
        && let Ok(bytes) = fs::read(&lrc)
    {
        let input = decode_text(&bytes);
        let parsed = parse_lrc_or_text(&input);
        if !parsed.lines.is_empty() {
            return parsed;
        }
    }

    // 2. ID3v2 SYLT (synced) and USLT (input/LRC) frames in MP3.
    if let Some(id3) = read_id_3_lyrics(path)
        && !id3.lines.is_empty()
    {
        return id3;
    }

    // 3. USLT, Vorbis LYRICS/UNSYNCEDLYRICS, and MP4 ©lyr via lofty.
    if let Some(embedded) = read_embedded_lyrics(path) {
        let parsed = parse_lrc_or_text(&embedded);
        if !parsed.lines.is_empty() {
            return parsed;
        }
    }

    LyricsResult {
        sync: false,
        lines: Vec::new(),
    }
}

fn decode_text(bytes: &[u8]) -> String {
    let sin_bom = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    if let Ok(s) = std::str::from_utf8(sin_bom) {
        s.to_string()
    } else {
        // Respaldo Latin-1 (ISO-8859-1).
        sin_bom.iter().map(|&b| char::from(b)).collect()
    }
}

/// Parses LRC text (multiple tags per line, `[offset:]`, metadata stripped,
/// word tags `<00:01.20>` removed). If there are no timestamps,
/// returns the text as unsynced lines.
pub fn parse_lrc_or_text(input: &str) -> LyricsResult {
    let mut offset_ms: i64 = 0;
    let mut with_time: Vec<(i64, usize, String)> = Vec::new();
    let mut order = 0usize;

    for raw in input.lines() {
        let line = raw.trim_end_matches('\r');
        let mut rest = line.trim_start();
        let mut marks: Vec<i64> = Vec::new();

        while let Some(after_open) = rest.strip_prefix('[') {
            let Some(end) = after_open.find(']') else {
                break;
            };
            let tag = &after_open[..end];
            if let Some(ms) = parse_timestamp(tag) {
                marks.push(ms);
                rest = &after_open[end + 1..];
            } else if let Some(off_s) = tag
                .strip_prefix("offset:")
                .or_else(|| tag.strip_prefix("OFFSET:"))
            {
                if let Ok(v) = off_s.trim().parse::<i64>() {
                    offset_ms = v;
                }
                rest = &after_open[end + 1..];
            } else if is_lrc_tag(tag) {
                rest = &after_open[end + 1..];
            } else {
                break;
            }
        }

        if !marks.is_empty() {
            let clean = remove_word_marks(rest).trim().to_string();
            for t in marks {
                with_time.push((t, order, clean.clone()));
                order += 1;
            }
        }
    }

    if !with_time.is_empty() {
        // Apply `[offset:]` in ms and sort by time, preserving original order on ties.
        for (t, _, _) in &mut with_time {
            *t = (*t + offset_ms).max(0);
        }
        with_time.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        let lines = with_time
            .into_iter()
            .map(|(t, _, text)| LyricsLine { t, text })
            .collect();
        return LyricsResult { sync: true, lines };
    }

    // No timestamps: unsynced lyrics.
    let lines: Vec<LyricsLine> = input
        .lines()
        .map(|l| l.trim_end_matches('\r').trim())
        .filter(|l| !(l.starts_with('[') && l.ends_with(']') && is_lrc_tag(&l[1..l.len() - 1])))
        .map(|l| LyricsLine {
            t: 0,
            text: remove_word_marks(l).trim().to_string(),
        })
        .collect();
    // Trim empty lines from both ends so we do not return blank lines.
    let ini = lines.iter().position(|l| !l.text.is_empty());
    let end = lines.iter().rposition(|l| !l.text.is_empty());
    let lines = match (ini, end) {
        (Some(a), Some(b)) => lines[a..=b].to_vec(),
        _ => Vec::new(),
    };
    LyricsResult { sync: false, lines }
}

/// Parses `mm:ss`, `mm:ss.xx` or `mm:ss.xxx` (also `mm:ss:xx`) to milliseconds.
fn parse_timestamp(s: &str) -> Option<i64> {
    let (min_s, rest) = s.trim().split_once(':')?;
    if min_s.is_empty() || !min_s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let min = min_s.parse::<i64>().ok()?;
    let (seg_s, frac_ms) =
        if let Some((a, b)) = rest.split_once('.').or_else(|| rest.split_once(':')) {
            if b.is_empty() || !b.bytes().all(|c| c.is_ascii_digit()) {
                return None;
            }
            let ms = match b.len() {
                1 => b.parse::<i64>().ok()? * 100,
                2 => b.parse::<i64>().ok()? * 10,
                _ => b[..3].parse::<i64>().ok()?,
            };
            (a, ms)
        } else {
            (rest, 0)
        };
    if seg_s.is_empty() || seg_s.len() > 2 || !seg_s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let seg = seg_s.parse::<i64>().ok()?;
    Some((min * 60 + seg) * 1000 + frac_ms)
}

fn is_lrc_tag(tag: &str) -> bool {
    let Some((key, _)) = tag.split_once(':') else {
        return false;
    };
    !key.is_empty() && key.bytes().all(|b| b.is_ascii_alphabetic())
}

/// Strips word-level timestamps like `<00:01.20>` (Enhanced LRC).
fn remove_word_marks(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    let bytes = s.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'<'
            && let Some(rel) = s[i + 1..].find('>')
            && parse_timestamp(&s[i + 1..i + 1 + rel]).is_some()
        {
            i += rel + 2;
            continue;
        }
        if let Some(ch) = s[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn read_embedded_lyrics(path: &Path) -> Option<String> {
    let tagged = lofty::read_from_path(path).ok()?;
    for tag in tagged.tags() {
        if let Some(s) = tag.get_string(&ItemKey::Lyrics)
            && !s.trim().is_empty()
        {
            return Some(s.to_string());
        }
        for item in tag.items() {
            if let ItemKey::Unknown(k) = item.key()
                && matches!(
                    k.to_ascii_uppercase().as_str(),
                    "LYRICS" | "UNSYNCEDLYRICS" | "UNSYNCED LYRICS" | "USLT"
                )
                && let Some(s) = item.value().text()
                && !s.trim().is_empty()
            {
                return Some(s.to_string());
            }
        }
    }
    None
}

/// Reads ID3v2.3 / ID3v2.4 `SYLT` (synced) or `USLT` (input/LRC) frames.
fn read_id_3_lyrics(path: &Path) -> Option<LyricsResult> {
    let bytes = fs::read(path).ok()?;
    if bytes.len() < 10 || &bytes[0..3] != b"ID3" {
        return None;
    }
    let ver = bytes[3];
    if ver != 3 && ver != 4 {
        return None;
    }
    let flags = bytes[5];
    let tag_size = synchsafe(&bytes[6..10]);
    let end = (10 + tag_size).min(bytes.len());
    let mut pos = 10usize;
    if (flags & 0x40) != 0 && pos + 4 <= end {
        let ext = if ver == 4 {
            synchsafe(&bytes[pos..pos + 4])
        } else {
            u32::from_be_bytes(bytes[pos..pos + 4].try_into().ok()?) as usize + 4
        };
        pos = pos.saturating_add(ext);
    }

    let mut uslt_text: Option<String> = None;
    while pos + 10 <= end {
        let id = &bytes[pos..pos + 4];
        if id == [0, 0, 0, 0] {
            break;
        }
        let fsize = if ver == 4 {
            synchsafe(&bytes[pos + 4..pos + 8])
        } else {
            u32::from_be_bytes(bytes[pos + 4..pos + 8].try_into().ok()?) as usize
        };
        let start = pos + 10;
        let end_frame = start.checked_add(fsize)?;
        if end_frame > end {
            break;
        }
        if id == b"SYLT"
            && let Some(sylt) = parse_sylt_body(&bytes[start..end_frame])
            && !sylt.is_empty()
        {
            return Some(LyricsResult {
                sync: true,
                lines: sylt,
            });
        }
        if id == b"USLT"
            && uslt_text.is_none()
            && let Some(txt) = parse_uslt_body(&bytes[start..end_frame])
        {
            uslt_text = Some(txt);
        }
        pos = end_frame;
    }
    uslt_text.map(|t| parse_lrc_or_text(&t))
}

fn parse_uslt_body(data: &[u8]) -> Option<String> {
    // Format: encoding(1) + lang(3) + desc(nul) + text
    if data.len() < 5 {
        return None;
    }
    let enc = data[0];
    let (_, consumed) = read_id_3_string(&data[4..], enc)?;
    let rest = &data[4 + consumed..];
    let input = match enc {
        0 => rest.iter().map(|&b| char::from(b)).collect(),
        3 => String::from_utf8_lossy(rest).into_owned(),
        1 | 2 => decode_utf_16(rest, enc == 2),
        _ => return None,
    };
    let clean = input.trim_end_matches('\0');
    (!clean.trim().is_empty()).then(|| clean.to_string())
}

fn synchsafe(b: &[u8]) -> usize {
    ((usize::from(b[0] & 0x7f)) << 21)
        | ((usize::from(b[1] & 0x7f)) << 14)
        | ((usize::from(b[2] & 0x7f)) << 7)
        | usize::from(b[3] & 0x7f)
}

fn parse_sylt_body(data: &[u8]) -> Option<Vec<LyricsLine>> {
    // Formato: encoding(1) + lang(3) + timestamp_format(1) + content_type(1) + desc(nul) + entries
    if data.len() < 7 {
        return None;
    }
    let enc = data[0];
    let ts_fmt = data[4]; // 2 = milisegundos
    if ts_fmt != 2 {
        return None;
    }
    let mut i = 6usize;
    // Skip NUL-terminated descriptor (1 byte for enc 0/3, 2 bytes for enc 1/2).
    let (_, next_i) = read_id_3_string(&data[i..], enc)?;
    i += next_i;

    let mut out = Vec::new();
    while i < data.len() {
        let Some((txt, consumed)) = read_id_3_string(&data[i..], enc) else {
            break;
        };
        i += consumed;
        if i + 4 > data.len() {
            break;
        }
        let ts = u32::from_be_bytes(data[i..i + 4].try_into().ok()?) as i64;
        i += 4;
        let clean = txt.trim_matches(['\r', '\n']).to_string();
        out.push(LyricsLine { t: ts, text: clean });
    }
    out.sort_by_key(|l| l.t);
    Some(out)
}

fn read_id_3_string(data: &[u8], enc: u8) -> Option<(String, usize)> {
    match enc {
        0 => {
            let pos = data.iter().position(|&b| b == 0)?;
            let s: String = data[..pos].iter().map(|&b| char::from(b)).collect();
            Some((s, pos + 1))
        }
        3 => {
            let pos = data.iter().position(|&b| b == 0)?;
            Some((String::from_utf8_lossy(&data[..pos]).into_owned(), pos + 1))
        }
        1 | 2 => {
            let mut pos = 0;
            while pos + 1 < data.len() {
                if data[pos] == 0 && data[pos + 1] == 0 {
                    let raw = &data[..pos];
                    let s = decode_utf_16(raw, enc == 2);
                    return Some((s, pos + 2));
                }
                pos += 2;
            }
            None
        }
        _ => None,
    }
}

fn decode_utf_16(raw: &[u8], default_big_endian: bool) -> String {
    let (be, body) = if raw.starts_with(&[0xFE, 0xFF]) {
        (true, &raw[2..])
    } else if raw.starts_with(&[0xFF, 0xFE]) {
        (false, &raw[2..])
    } else {
        (default_big_endian, raw)
    };
    let units: Vec<u16> = body
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&[a, b]| {
            if be {
                u16::from_be_bytes([a, b])
            } else {
                u16::from_le_bytes([a, b])
            }
        })
        .collect();
    String::from_utf16_lossy(&units)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_full_lrc_with_offset_multiple_marks_and_words() {
        let src = "\u{feff}[ar:Artista]\n[ti:Tema]\n[offset:500]\n[00:01.00][00:10.50]<00:01.00>Hola <00:01.40>mundo\n[00:05.25]Segunda línea\n";
        let r = parse_lrc_or_text(src);
        assert!(r.sync);
        assert_eq!(r.lines.len(), 3);
        assert_eq!(
            r.lines[0],
            LyricsLine {
                t: 1500,
                text: "Hola mundo".into()
            }
        );
        assert_eq!(
            r.lines[1],
            LyricsLine {
                t: 5750,
                text: "Segunda línea".into()
            }
        );
        assert_eq!(
            r.lines[2],
            LyricsLine {
                t: 11000,
                text: "Hola mundo".into()
            }
        );
    }
}
