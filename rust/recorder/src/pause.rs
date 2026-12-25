//! Pausing: what arrives meanwhile is thrown away and the rest moves back, so the video has no gap.
use gstreamer::{self as gst, prelude::*};
use std::sync::{Arc, Mutex};

type Time = gst::ClockTime;

#[derive(Default)]
struct Times {
    since: Option<Time>, // paused right now, since then
    until: Time,         // when it last went on
    gone: Time,          // everything it was paused, added up
}

impl Times {
    fn toggle(&mut self, now: Time) -> bool {
        if let Some(since) = self.since.take() {
            self.until = now;
            self.gone += now.saturating_sub(since);
            return false;
        }
        self.since = Some(now);
        true
    }

    /// The moment it has in the video; `None` if it is not in it.
    fn place(&self, at: Time) -> Option<Time> {
        if self.since.is_some_and(|s| at >= s) || at < self.until {
            return None;
        }
        at.checked_sub(self.gone)
    }
}

/// Shared by the picture and the sound, so they never drift apart.
#[derive(Default, Clone)]
pub struct Cut(Arc<Mutex<Times>>);

impl Cut {
    /// Pauses or goes on; says whether it is now paused.
    pub fn toggle(&self, now: Time) -> bool {
        self.0.lock().unwrap().toggle(now)
    }

    pub fn on(&self, pad: &gst::Pad) {
        let times = self.0.clone();
        pad.add_probe(gst::PadProbeType::BUFFER, move |_, info| {
            let Some(buffer) = info.buffer_mut() else {
                return gst::PadProbeReturn::Ok;
            };
            let Some(at) = buffer.pts() else {
                return gst::PadProbeReturn::Ok;
            };
            let Some(place) = times.lock().unwrap().place(at) else {
                return gst::PadProbeReturn::Drop;
            };
            if place != at {
                let b = buffer.make_mut();
                b.set_pts(place);
                b.set_dts(None);
            }
            gst::PadProbeReturn::Ok
        });
    }
}

#[test]
fn a_pause_leaves_no_gap() {
    let s = Time::from_seconds;
    let mut t = Times::default();
    assert_eq!(t.place(s(3)), Some(s(3)));
    assert!(t.toggle(s(4)));
    assert_eq!(t.place(s(3)), Some(s(3)));
    assert_eq!(t.place(s(5)), None);
    assert!(!t.toggle(s(10)));
    assert_eq!(t.place(s(9)), None);
    assert_eq!(t.place(s(10)), Some(s(4)));
    assert!(t.toggle(s(12)) && !t.toggle(s(13)));
    assert_eq!(t.place(s(14)), Some(s(7)));
}
