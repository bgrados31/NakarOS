//! Fast ZIP central directory reading and legacy name decoding (CP850/Shift-JIS) via glib.
use super::*;
use nakar_language::t;
use std::io::{Seek, SeekFrom};

/// Decodes filename bytes: UTF-8 if valid; otherwise Shift-JIS or CP850 via `glib::convert`.
pub fn decode_name(bytes: &[u8], utf8_flag: bool) -> String {
    if let Ok(s) = std::str::from_utf8(bytes) {
        return s.to_string();
    }
    if utf8_flag {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    if seems_sjis(bytes)
        && let Ok((conv, _)) = glib::convert(bytes, "UTF-8", "SHIFT_JIS")
        && let Ok(s) = std::str::from_utf8(&conv)
    {
        return s.to_string();
    }
    if let Ok((conv, _)) = glib::convert(bytes, "UTF-8", "CP850")
        && let Ok(s) = std::str::from_utf8(&conv)
    {
        return s.to_string();
    }
    String::from_utf8_lossy(bytes).into_owned()
}

fn seems_sjis(b: &[u8]) -> bool {
    let mut i = 0;
    let mut pairs = 0usize;
    let mut katakana = 0usize;
    while i < b.len() {
        let c = b[i];
        if c < 0x80 {
            i += 1;
        } else if (0xA1..=0xDF).contains(&c) {
            katakana += 1;
            i += 1;
        } else if ((0x81..=0x9F).contains(&c) || (0xE0..=0xEF).contains(&c)) && i + 1 < b.len() {
            let t = b[i + 1];
            if (0x40..=0x7E).contains(&t) || (0x80..=0xFC).contains(&t) {
                pairs += 1;
                i += 2;
            } else {
                return false;
            }
        } else {
            return false;
        }
    }
    pairs > 0 && katakana <= pairs * 2
}

pub struct ZipInfo {
    pub comment: String,
    pub entries: Vec<Input>,
}

fn u16_le(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn u32_le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn u64_le(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes([
        b[o],
        b[o + 1],
        b[o + 2],
        b[o + 3],
        b[o + 4],
        b[o + 5],
        b[o + 6],
        b[o + 7],
    ])
}

fn dos_to_ms(time: u16, date: u16) -> i64 {
    let sec = i32::from((time & 0x1F) * 2);
    let min = i32::from((time >> 5) & 0x3F);
    let hour = i32::from((time >> 11) & 0x1F);
    let day = u32::from(date & 0x1F).max(1);
    let month = u32::from((date >> 5) & 0x0F).clamp(1, 12);
    let year = i32::from((date >> 9) & 0x7F) + 1980;
    local_to_ms(year, month, day, hour, min, sec)
}

pub fn read_cd(path: &Path) -> Result<ZipInfo> {
    let mut f = File::open(path)?;
    let file_len = f.metadata()?.len();
    if file_len < 22 {
        bail!(broken());
    }
    let tail_len = file_len.min(65_557) as usize;
    f.seek(SeekFrom::End(-(tail_len as i64)))?;
    let mut tail = vec![0u8; tail_len];
    f.read_exact(&mut tail)?;

    let eocd_pos = (0..=tail.len() - 22)
        .rev()
        .find(|&i| &tail[i..i + 4] == b"PK\x05\x06")
        .ok_or_else(broken)?;

    let comment_len = u16_le(&tail, eocd_pos + 20) as usize;
    let comment_bytes = tail
        .get(eocd_pos + 22..eocd_pos + 22 + comment_len)
        .unwrap_or(&[]);
    let comment = decode_name(comment_bytes, false);

    let mut cd_size = u64::from(u32_le(&tail, eocd_pos + 12));
    let mut cd_offset = u64::from(u32_le(&tail, eocd_pos + 16));
    let mut total_entries = u64::from(u16_le(&tail, eocd_pos + 10));

    // ZIP64 EOCD Locator support (20 bytes right before EOCD)
    if eocd_pos >= 20 && &tail[eocd_pos - 20..eocd_pos - 16] == b"PK\x06\x07" {
        let z64_off = u64_le(&tail, eocd_pos - 12);
        if z64_off + 56 <= file_len {
            let mut z64 = [0u8; 56];
            f.seek(SeekFrom::Start(z64_off))?;
            f.read_exact(&mut z64)?;
            if &z64[0..4] == b"PK\x06\x06" {
                total_entries = u64_le(&z64, 32);
                cd_size = u64_le(&z64, 40);
                cd_offset = u64_le(&z64, 48);
            }
        }
    }

    if cd_offset.saturating_add(cd_size) > file_len || cd_size > 256 * 1024 * 1024 {
        bail!(broken());
    }
    let mut cd = vec![0u8; cd_size as usize];
    f.seek(SeekFrom::Start(cd_offset))?;
    f.read_exact(&mut cd)?;

    let mut entries = Vec::with_capacity((total_entries as usize).min(200_000));
    let mut pos = 0usize;
    while pos + 46 <= cd.len() {
        if &cd[pos..pos + 4] != b"PK\x01\x02" {
            break;
        }
        let ver_made = u16_le(&cd, pos + 4);
        let flags = u16_le(&cd, pos + 8);
        let mod_time = u16_le(&cd, pos + 12);
        let mod_date = u16_le(&cd, pos + 14);
        let mut packed = u64::from(u32_le(&cd, pos + 20));
        let mut size = u64::from(u32_le(&cd, pos + 24));
        let name_len = u16_le(&cd, pos + 28) as usize;
        let extra_len = u16_le(&cd, pos + 30) as usize;
        let cmt_len = u16_le(&cd, pos + 32) as usize;
        let ext_attr = u32_le(&cd, pos + 38);
        pos += 46;
        if pos + name_len + extra_len + cmt_len > cd.len() {
            break;
        }
        let name_bytes = &cd[pos..pos + name_len];
        let extra = &cd[pos + name_len..pos + name_len + extra_len];
        pos += name_len + extra_len + cmt_len;

        let mut mtime = dos_to_ms(mod_time, mod_date);
        // Extra fields: ZIP64 (0x0001) and Extended Timestamp (0x5455)
        let mut ep = 0;
        while ep + 4 <= extra.len() {
            let id = u16_le(extra, ep);
            let sz = u16_le(extra, ep + 2) as usize;
            ep += 4;
            if ep + sz > extra.len() {
                break;
            }
            let body = &extra[ep..ep + sz];
            if id == 0x0001 {
                let mut o = 0;
                if size == 0xFFFF_FFFF && o + 8 <= body.len() {
                    size = u64_le(body, o);
                    o += 8;
                }
                if packed == 0xFFFF_FFFF && o + 8 <= body.len() {
                    packed = u64_le(body, o);
                }
            } else if id == 0x5455 && body.len() >= 5 && (body[0] & 1) != 0 {
                mtime = i64::from(i32::from_le_bytes([body[1], body[2], body[3], body[4]])) * 1000;
            }
            ep += sz;
        }

        let path = decode_name(name_bytes, (flags & 0x0800) != 0).replace('\\', "/");
        let unix_mode = if (ver_made >> 8) == 3 {
            ext_attr >> 16
        } else {
            0
        };
        let is_symlink = (unix_mode & libc::S_IFMT) == libc::S_IFLNK;
        let dir = path.ends_with('/') || (unix_mode & libc::S_IFMT) == libc::S_IFDIR;
        entries.push(Input {
            path,
            size,
            packed,
            dir,
            mtime,
            encrypted: (flags & 1) != 0,
            mode: if unix_mode != 0 {
                unix_mode
            } else if dir {
                libc::S_IFDIR | 0o755
            } else {
                libc::S_IFREG | 0o644
            },
            link: if is_symlink {
                t("(link)").to_string()
            } else {
                String::new()
            },
        });
    }
    Ok(ZipInfo { comment, entries })
}
