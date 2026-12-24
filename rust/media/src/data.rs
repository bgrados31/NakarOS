use super::*;
use exif::{Exif, In, Tag, Value};
use nakar_language::t;
use serde_json::json;
use std::io::BufReader;

struct Data(Exif);
impl Data {
    fn value(&self, t: Tag) -> Option<&Value> {
        Some(&self.0.get_field(t, In::PRIMARY)?.value)
    }
    fn text(&self, t: Tag) -> String {
        if let Some(Value::Ascii(v)) = self.value(t)
            && let Some(s) = v.first()
        {
            return String::from_utf8_lossy(s).trim().to_owned();
        }
        String::new()
    }
    fn number(&self, t: Tag, i: usize) -> Option<f64> {
        let Value::Rational(v) = self.value(t)? else {
            return None;
        };
        let n = v.get(i)?.to_f64();
        n.is_finite().then_some(n)
    }
    fn whole(&self, t: Tag) -> Option<u32> {
        self.value(t)?.get_uint(0)
    }
    fn camera(&self) -> String {
        let make = self.text(Tag::Make);
        let mark = make.split_whitespace().next().unwrap_or("");
        let model = self.text(Tag::Model);
        if model.to_uppercase().starts_with(&mark.to_uppercase()) {
            return model;
        }
        let mut name = mark.to_owned();
        if mark.len() > 4
            && mark == mark.to_uppercase()
            && let Some(s) = name.get_mut(1..)
        {
            s.make_ascii_lowercase()
        }
        format!("{name} {model}")
    }
    fn date(&self) -> String {
        for tag in [Tag::DateTimeOriginal, Tag::DateTime] {
            let text = self.text(tag);
            if let Some(s) = text.get(..16)
                && !s.starts_with("0000")
                && s.bytes().zip(b"0000:00:00 00:00").all(|(c, &m)| {
                    if m == b'0' {
                        c.is_ascii_digit()
                    } else {
                        c == m
                    }
                })
            {
                return format!("{}/{}/{} · {}", &s[8..10], &s[5..7], &s[..4], &s[11..]);
            }
        }
        String::new()
    }
    fn exposure(&self) -> String {
        let decimal =
            |n: f64| nakar_language::decimal(format!("{n:.1}").trim_end_matches(".0").into());
        let mut parts = vec![];
        if let Some(Value::Rational(values)) = self.value(Tag::ExposureTime)
            && let Some(r) = values.first()
        {
            let (a, b) = (r.num, r.denom);
            parts.push(if a == 0 || b == 0 {
                format!("({a}/{b})")
            } else if a < b && b % a == 0 {
                format!("1/{} s", b / a)
            } else {
                let n = r.to_f64();
                let dec = (5 - n.log10().floor() as i32).clamp(1, 15) as usize;
                format!(
                    "{} s",
                    format!("{n:.dec$}")
                        .trim_end_matches('0')
                        .trim_end_matches('.')
                )
            });
        }
        if let Some(n) = self.number(Tag::FNumber, 0) {
            parts.push(format!("f/{}", decimal(n)))
        }
        if let Some(n) = self.whole(Tag::PhotographicSensitivity) {
            parts.push(format!("ISO {n}"))
        }
        if let Some(n) = self.number(Tag::FocalLength, 0) {
            parts.push(format!("{} mm", decimal(n)))
        }
        parts.join(" · ")
    }
    fn gps(&self) -> Option<[f64; 2]> {
        let degrees = |t, r, sign| {
            let mut n = self.number(t, 0)? + self.number(t, 1)? / 60. + self.number(t, 2)? / 3600.;
            if self.text(r).to_uppercase().starts_with(sign) {
                n = -n
            }
            Some(n)
        };
        let a = degrees(Tag::GPSLatitude, Tag::GPSLatitudeRef, 'S')?;
        let b = degrees(Tag::GPSLongitude, Tag::GPSLongitudeRef, 'W')?;
        (a != 0. || b != 0.).then(|| [a, b].map(|n| (n * 1e6).round_ties_even() / 1e6))
    }
}
pub fn read(p: &Path) -> serde_json::Value {
    let Some(d) = fs::File::open(p)
        .ok()
        .and_then(|f| {
            exif::Reader::new()
                .read_from_container(&mut BufReader::new(f))
                .ok()
        })
        .map(Data)
    else {
        return json!({"rows":[],"gps":null});
    };
    let gps = d.gps();
    let place = gps
        .map(|[a, b]| {
            nakar_language::decimal(format!(
                "{:.4}° {} · {:.4}° {}",
                a.abs(),
                if a >= 0. { "N" } else { "S" },
                b.abs(),
                if b >= 0. { "E" } else { "O" }
            ))
        })
        .unwrap_or_default();
    let flash = d
        .whole(Tag::Flash)
        .map(|n| if n & 1 == 1 { t("Yes") } else { t("No") })
        .unwrap_or("");
    let row_list = [
        (t("Camera"), d.camera()),
        (t("Lens"), d.text(Tag::LensModel)),
        (t("Taken"), d.date()),
        (t("Exposure"), d.exposure()),
        (t("Flash"), flash.to_owned()),
        (t("SOFTWARE"), d.text(Tag::Software)),
        (t("AUTHOR"), d.text(Tag::Artist)),
        (t("PLACE"), place),
    ];
    let rows: Vec<_> = row_list
        .into_iter()
        .filter(|(_, v)| !v.trim().is_empty())
        .map(|(k, v)| (k, v.split_whitespace().collect::<Vec<_>>().join(" ")))
        .collect();
    json!({"rows":rows,"gps":gps})
}
