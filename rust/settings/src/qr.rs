//! Standard QR encoder (ISO/IEC 18004, byte mode, level L error correction, versions 1–10) in pure Rust.
//! Used to share Wi-Fi networks (`WIFI:T:WPA;S:...;P:...;;`) with no external dependencies.
use serde_json::{Value as V, json};

/// Version parameters (1..=10) for error correction level L:
/// (data capacity in bytes, ECC bytes per block, number of blocks, alignment centers).
const VERSIONS_L: &[(usize, usize, usize, &[usize])] = &[
    (19, 7, 1, &[]),
    (34, 10, 1, &[6, 18]),
    (55, 15, 1, &[6, 22]),
    (80, 20, 1, &[6, 26]),
    (108, 26, 1, &[6, 30]),
    (136, 18, 2, &[6, 34]),
    (156, 20, 2, &[6, 22, 38]),
    (194, 24, 2, &[6, 24, 42]),
    (232, 30, 2, &[6, 26, 46]),
    (274, 18, 4, &[6, 28, 50]),
];

fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut r = 0u8;
    for _ in 0..8 {
        if (b & 1) != 0 {
            r ^= a;
        }
        let hi = (a & 0x80) != 0;
        a <<= 1;
        if hi {
            a ^= 0x1d;
        }
        b >>= 1;
    }
    r
}

fn rs_generator(degree: usize) -> Vec<u8> {
    let mut poly = vec![1u8];
    let mut root = 1u8;
    for _ in 0..degree {
        let mut next = vec![0u8; poly.len() + 1];
        for (i, &c) in poly.iter().enumerate() {
            next[i] ^= c;
            next[i + 1] ^= gf_mul(c, root);
        }
        poly = next;
        root = gf_mul(root, 2);
    }
    poly
}

fn rs_remainder(data: &[u8], degree: usize) -> Vec<u8> {
    let poly_gen = rs_generator(degree);
    let mut rem = vec![0u8; degree];
    for &b in data {
        let factor = b ^ rem[0];
        rem.rotate_left(1);
        rem[degree - 1] = 0;
        for (r, &g) in rem.iter_mut().zip(&poly_gen[1..]) {
            *r ^= gf_mul(g, factor);
        }
    }
    rem
}

fn choose_version(len: usize) -> Option<usize> {
    for (i, &(cap, _, _, _)) in VERSIONS_L.iter().enumerate() {
        let ver = i + 1;
        let overhead_bits = 4 + if ver <= 9 { 8 } else { 16 };
        if overhead_bits + len * 8 <= cap * 8 {
            return Some(ver);
        }
    }
    None
}

fn build_codewords(data: &[u8], ver: usize) -> Vec<u8> {
    let (total_data, ecc_len, blocks, _) = VERSIONS_L[ver - 1];
    let mut bits = Vec::with_capacity(total_data * 8);
    let push_bits = |bits: &mut Vec<bool>, val: usize, count: usize| {
        for shift in (0..count).rev() {
            bits.push(((val >> shift) & 1) != 0);
        }
    };

    // Modo byte (0100) + longitud + bytes
    push_bits(&mut bits, 0b0100, 4);
    push_bits(&mut bits, data.len(), if ver <= 9 { 8 } else { 16 });
    for &b in data {
        push_bits(&mut bits, usize::from(b), 8);
    }
    // Terminator up to 4 bits and padding to a multiple of 8
    let term = (total_data * 8 - bits.len()).min(4);
    push_bits(&mut bits, 0, term);
    while !bits.len().is_multiple_of(8) {
        bits.push(false);
    }

    let mut raw = Vec::with_capacity(total_data);
    for chunk in bits.as_chunks::<8>().0 {
        let mut byte = 0u8;
        for &bit in chunk {
            byte = (byte << 1) | u8::from(bit);
        }
        raw.push(byte);
    }
    let pads = [0xec_u8, 0x11_u8];
    let mut pad_i = 0;
    while raw.len() < total_data {
        raw.push(pads[pad_i & 1]);
        pad_i += 1;
    }

    // Split into blocks (for versions 1..10 level L all blocks have the same size except V10)
    let short_len = total_data / blocks;
    let long_count = total_data % blocks;
    let short_count = blocks - long_count;

    let mut data_blocks: Vec<&[u8]> = Vec::with_capacity(blocks);
    let mut ecc_blocks: Vec<Vec<u8>> = Vec::with_capacity(blocks);
    let mut pos = 0;
    for b in 0..blocks {
        let blen = if b < short_count {
            short_len
        } else {
            short_len + 1
        };
        let slice = &raw[pos..pos + blen];
        pos += blen;
        data_blocks.push(slice);
        ecc_blocks.push(rs_remainder(slice, ecc_len));
    }

    let mut out = Vec::with_capacity(total_data + ecc_len * blocks);
    for col in 0..=(short_len) {
        for blk in &data_blocks {
            if col < blk.len() {
                out.push(blk[col]);
            }
        }
    }
    for col in 0..ecc_len {
        for ecc in &ecc_blocks {
            out.push(ecc[col]);
        }
    }
    out
}

fn bch_format(mask: usize) -> u32 {
    // Level L = 01 (bits 4..3), mask (bits 2..0)
    let data = ((0b01_u32) << 3) | (mask as u32);
    let mut rem = data << 10;
    for shift in (0..=4).rev() {
        if ((rem >> (shift + 10)) & 1) != 0 {
            rem ^= 0x537 << shift;
        }
    }
    ((data << 10) | rem) ^ 0x5412
}

fn bch_version(ver: usize) -> u32 {
    let data = ver as u32;
    let mut rem = data << 12;
    for shift in (0..=5).rev() {
        if ((rem >> (shift + 12)) & 1) != 0 {
            rem ^= 0x1f25 << shift;
        }
    }
    (data << 12) | rem
}

fn apply_mask(mask: usize, r: usize, c: usize) -> bool {
    match mask {
        0 => (r + c).is_multiple_of(2),
        1 => r.is_multiple_of(2),
        2 => c.is_multiple_of(3),
        3 => (r + c).is_multiple_of(3),
        4 => ((r / 2) + (c / 3)).is_multiple_of(2),
        5 => ((r * c) % 2) + ((r * c) % 3) == 0,
        6 => (((r * c) % 2) + ((r * c) % 3)).is_multiple_of(2),
        _ => (((r + c) % 2) + ((r * c) % 3)).is_multiple_of(2),
    }
}

fn penalty(mods: &[bool], size: usize) -> usize {
    let mut score = 0usize;
    let at = |r: usize, c: usize| mods[r * size + c];

    // Rule 1: horizontal and vertical runs
    for r in 0..size {
        let mut run = 1usize;
        for c in 1..size {
            if at(r, c) == at(r, c - 1) {
                run += 1;
            } else {
                if run >= 5 {
                    score += run - 2;
                }
                run = 1;
            }
        }
        if run >= 5 {
            score += run - 2;
        }
    }
    for c in 0..size {
        let mut run = 1usize;
        for r in 1..size {
            if at(r, c) == at(r - 1, c) {
                run += 1;
            } else {
                if run >= 5 {
                    score += run - 2;
                }
                run = 1;
            }
        }
        if run >= 5 {
            score += run - 2;
        }
    }
    // Rule 2: 2x2 blocks
    for r in 0..size - 1 {
        for c in 0..size - 1 {
            let v = at(r, c);
            if v == at(r, c + 1) && v == at(r + 1, c) && v == at(r + 1, c + 1) {
                score += 3;
            }
        }
    }
    // Rule 4: light/dark balance
    let dark = mods.iter().filter(|&&b| b).count();
    let pct = (dark * 100) / mods.len();
    score += (pct.abs_diff(50) / 5) * 10;
    score
}

/// Generates a QR matrix (`size` × `size`) as a row-major vector of `0`/`1`.
pub fn encode(text: &str) -> Option<(usize, Vec<u8>)> {
    let bytes = text.as_bytes();
    let ver = choose_version(bytes.len())?;
    let size = ver * 4 + 17;
    let codewords = build_codewords(bytes, ver);

    let mut base = vec![false; size * size];
    let mut func = vec![false; size * size];
    let set_fn = |base: &mut [bool], func: &mut [bool], r: usize, c: usize, val: bool| {
        base[r * size + c] = val;
        func[r * size + c] = true;
    };

    // Finder patterns (3 corners) + separators
    for (or, oc) in [(0usize, 0usize), (0, size - 7), (size - 7, 0)] {
        for dr in -1isize..=7 {
            for dc in -1isize..=7 {
                let rr = or as isize + dr;
                let cc = oc as isize + dc;
                if rr < 0 || cc < 0 || rr >= size as isize || cc >= size as isize {
                    continue;
                }
                let inside = (0..7).contains(&dr) && (0..7).contains(&dc);
                let dark = inside
                    && (dr == 0
                        || dr == 6
                        || dc == 0
                        || dc == 6
                        || ((2..=4).contains(&dr) && (2..=4).contains(&dc)));
                set_fn(&mut base, &mut func, rr as usize, cc as usize, dark);
            }
        }
    }

    // Timing lines
    for i in 8..size - 8 {
        if !func[6 * size + i] {
            set_fn(&mut base, &mut func, 6, i, i.is_multiple_of(2));
        }
        if !func[i * size + 6] {
            set_fn(&mut base, &mut func, i, 6, i.is_multiple_of(2));
        }
    }

    // Alignment patterns
    let align = VERSIONS_L[ver - 1].3;
    for &ar in align {
        for &ac in align {
            if func[ar * size + ac] {
                continue;
            }
            for dr in -2isize..=2 {
                for dc in -2isize..=2 {
                    let dark = dr.abs().max(dc.abs()) != 1;
                    set_fn(
                        &mut base,
                        &mut func,
                        (ar as isize + dr) as usize,
                        (ac as isize + dc) as usize,
                        dark,
                    );
                }
            }
        }
    }

    // Reserve format areas and fixed dark module
    for i in 0..9 {
        if i != 6 {
            set_fn(&mut base, &mut func, 8, i, false);
            set_fn(&mut base, &mut func, i, 8, false);
        }
    }
    for i in 0..8 {
        set_fn(&mut base, &mut func, 8, size - 1 - i, false);
    }
    for i in 0..7 {
        set_fn(&mut base, &mut func, size - 1 - i, 8, false);
    }
    set_fn(&mut base, &mut func, size - 8, 8, true);

    // Version info for V7..=10
    if ver >= 7 {
        let bits = bch_version(ver);
        for i in 0..18 {
            let dark = ((bits >> i) & 1) != 0;
            let a = size - 11 + (i % 3);
            let b = i / 3;
            set_fn(&mut base, &mut func, a, b, dark);
            set_fn(&mut base, &mut func, b, a, dark);
        }
    }

    // Place data bits in a right-to-left zigzag
    let mut bit_idx = 0usize;
    let total_bits = codewords.len() * 8;
    let mut upward = true;
    let mut col = (size - 1) as isize;
    while col > 0 {
        if col == 6 {
            col -= 1;
        }
        for step in 0..size {
            let r = if upward { size - 1 - step } else { step };
            for dx in 0..=1 {
                let c = (col - dx) as usize;
                if !func[r * size + c] {
                    let dark = if bit_idx < total_bits {
                        let byte = codewords[bit_idx / 8];
                        ((byte >> (7 - (bit_idx % 8))) & 1) != 0
                    } else {
                        false
                    };
                    base[r * size + c] = dark;
                    bit_idx += 1;
                }
            }
        }
        upward = !upward;
        col -= 2;
    }

    // Try all 8 masks and keep the one with the lowest penalty
    let mut best_mods = Vec::new();
    let mut best_score = usize::MAX;
    for mask in 0..8 {
        let mut cur = base.clone();
        for r in 0..size {
            for c in 0..size {
                if !func[r * size + c] && apply_mask(mask, r, c) {
                    cur[r * size + c] = !cur[r * size + c];
                }
            }
        }
        let fmt = bch_format(mask);
        let fbit = |i: usize| ((fmt >> i) & 1) != 0;
        for i in 0..6 {
            cur[8 * size + i] = fbit(14 - i);
        }
        cur[8 * size + 7] = fbit(8);
        cur[8 * size + 8] = fbit(7);
        cur[7 * size + 8] = fbit(6);
        for i in 0..6 {
            cur[(5 - i) * size + 8] = fbit(5 - i);
        }
        for i in 0..8 {
            cur[8 * size + (size - 1 - i)] = fbit(i);
        }
        for i in 0..7 {
            cur[(size - 1 - i) * size + 8] = fbit(14 - i);
        }
        let sc = penalty(&cur, size);
        if sc < best_score {
            best_score = sc;
            best_mods = cur;
        }
    }

    Some((size, best_mods.into_iter().map(u8::from).collect()))
}

fn escape_wifi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(c, '\\' | ';' | ',' | ':' | '"') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Builds the standard `WIFI:T:...;S:...;P:...;;` string and its QR matrix in JSON.
pub fn wifi_qr_json(ssid: &str, password: &str, security: &str, hidden: bool) -> Option<V> {
    let auth = match security.to_ascii_lowercase().as_str() {
        "" | "open" | "none" | "nopass" => "nopass",
        "wep" => "WEP",
        _ => "WPA",
    };
    let mut payload = format!("WIFI:T:{auth};S:{};", escape_wifi(ssid));
    if auth != "nopass" && !password.is_empty() {
        payload.push_str(&format!("P:{};", escape_wifi(password)));
    }
    if hidden {
        payload.push_str("H:true;");
    }
    payload.push(';');
    let (size, modules) = encode(&payload)?;
    Some(json!({
        "size": size,
        "modules": modules,
        "payload": payload,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_qr_and_finders() {
        let (size, mods) = encode("WIFI:T:WPA;S:MiCasa;P:clave123;;").unwrap();
        assert_eq!(size, 25); // version 2 (32 bytes -> V2 cap 34)
        assert_eq!(mods.len(), size * size);
        // Esquina superior izquierda: marco 7x7 oscuro
        for i in 0..7 {
            assert_eq!(mods[i], 1);
            assert_eq!(mods[6 * size + i], 1);
            assert_eq!(mods[i * size], 1);
            assert_eq!(mods[i * size + 6], 1);
        }
        // Dark 3x3 finder center
        assert_eq!(mods[3 * size + 3], 1);
        // Fixed dark module at (size-8, 8)
        assert_eq!(mods[(size - 8) * size + 8], 1);
    }

    #[test]
    fn qr_escape_wifi() {
        let v = wifi_qr_json("Casa;5G", "a:b\\c", "wpa2", true).unwrap();
        assert_eq!(
            v["payload"].as_str().unwrap(),
            "WIFI:T:WPA;S:Casa\\;5G;P:a\\:b\\\\c;H:true;;"
        );
    }

    #[test]
    fn qr_long_version() {
        let long = "x".repeat(200);
        let (size, mods) = encode(&long).unwrap();
        assert!(size >= 53);
        assert_eq!(mods.len(), size * size);
    }
}
