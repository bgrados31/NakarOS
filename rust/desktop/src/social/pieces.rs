//! A theme in pieces: always the same ones for the same content, so a new version only takes what changed up and down.
use crate::pack::Kind;
use anyhow::{Context, Result};
use std::{
    fs,
    io::{Read, Write},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

/// Smallest, usual and largest size of a piece
const SIZES: (usize, usize, usize) = (256 << 10, 1 << 20, 4 << 20);
pub(super) const MOST: usize = SIZES.2;

fn walk(d: &Path, at: &Path, to: &mut Vec<(PathBuf, PathBuf)>) -> Result<()> {
    let mut l: Vec<_> = fs::read_dir(d)?.flatten().map(|e| e.path()).collect();
    l.sort();
    for p in l {
        let name = at.join(p.file_name().context("name")?);
        // Through the links: what is shared is the content
        if fs::metadata(&p)?.is_dir() {
            walk(&p, &name, to)?;
        } else {
            to.push((p, name));
        }
    }
    Ok(())
}
/// Everything of a folder in one file, always the same for the same content: in order, and without dates or owners.
fn bundle(d: &Path, id: &str, to: impl Write) -> Result<()> {
    let mut files = vec![];
    walk(d, Path::new(id), &mut files)?;
    let mut tar = tar::Builder::new(to);
    for (from, name) in files {
        let mut f = fs::File::open(&from)?;
        let m = f.metadata()?;
        let mut h = tar::Header::new_gnu();
        h.set_size(m.len());
        h.set_mode(if m.permissions().mode() & 0o100 == 0 {
            0o644
        } else {
            0o755
        });
        h.set_mtime(0);
        tar.append_data(&mut h, &name, &mut f)?;
    }
    tar.finish()?;
    Ok(())
}
/// The file of something of one's own, ready to be cut.
pub(super) fn whole(kind: Kind, d: &Path, id: &str, to: &Path) -> Result<()> {
    crate::pack::staged(kind, d, id, |root| {
        bundle(
            root,
            id,
            std::io::BufWriter::with_capacity(1 << 20, fs::File::create(to)?),
        )
    })
}

/// Cuts a file where its content says, not every so many bytes: what is inserted in the middle only changes the pieces it touches.
pub(super) fn cut(f: &Path, mut each: impl FnMut(Vec<u8>, u64) -> Result<()>) -> Result<()> {
    let mut f = fs::File::open(f)?;
    let (mut b, mut at, mut end) = (Vec::with_capacity(2 * MOST), 0u64, false);
    loop {
        while !end && b.len() < MOST {
            let before = b.len();
            (&mut f)
                .take((2 * MOST - before) as u64)
                .read_to_end(&mut b)?;
            end = b.len() == before;
        }
        if b.is_empty() {
            return Ok(());
        }
        let long = fastcdc::v2020::FastCDC::new(&b, SIZES.0, SIZES.1, SIZES.2)
            .next()
            .map_or(b.len(), |c| c.length);
        let rest = b.split_off(long);
        each(std::mem::replace(&mut b, rest), at)?;
        at += long as u64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pieces(b: &[u8]) -> Vec<Vec<u8>> {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("f"), b).unwrap();
        let mut l = vec![];
        cut(&d.path().join("f"), |p, at| {
            assert_eq!(at as usize, l.iter().map(Vec::len).sum::<usize>());
            l.push(p);
            Ok(())
        })
        .unwrap();
        assert_eq!(l.concat(), b);
        l
    }

    #[test]
    fn a_small_change_only_touches_its_piece() {
        // Something that does not repeat, without needing chance
        let mut n = 1u64;
        let a: Vec<u8> = (0..12 << 20)
            .map(|_| {
                n = n
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                (n >> 56) as u8
            })
            .collect();
        let mut b = a.clone();
        b.splice(5 << 20..5 << 20, *b"something new");
        let (x, y) = (pieces(&a), pieces(&b));
        assert!(x.len() > 4 && x.iter().all(|p| p.len() <= MOST));
        let new = y.iter().filter(|p| !x.contains(p)).count();
        assert!(new <= 2, "{new} of {}", y.len());
        assert!(pieces(b"").is_empty() && pieces(b"x").len() == 1);
    }

    #[test]
    fn the_same_content_gives_the_same_file() {
        let d = tempfile::tempdir().unwrap();
        let mut l = vec![];
        for order in [["b", "a"], ["a", "b"]] {
            let r = d.path().join(order[0]);
            fs::create_dir_all(r.join("in")).unwrap();
            for n in order {
                fs::write(r.join("in").join(n), n).unwrap();
            }
            let mut out = vec![];
            bundle(&r, "it", &mut out).unwrap();
            l.push(out);
        }
        assert_eq!(l[0], l[1]);
    }
}
