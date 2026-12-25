//! Who compresses the video: the graphics card if it can, and otherwise the processor.
use gstreamer::{self as gst, prelude::*};
use std::{
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

pub struct Encoder {
    pub name: &'static str,
    /// From `crop` to the compressed video. `size` holds the caps that fix the size.
    pub chain: &'static str,
    /// The longest side it takes.
    pub most: i32,
}

// Same quality all the way through, whatever it takes; no frames that look ahead, which would only add delay.
// The first one that works is used. Intel and AMD go first: on a laptop with two cards, NVIDIA stays asleep.
const CARDS: [Encoder; 3] = [
    Encoder {
        name: "va",
        chain: "videocrop name=crop ! vapostproc add-borders=true ! capsfilter name=size caps=\"video/x-raw(memory:VAMemory),format=NV12\" !
                vah264enc rate-control=cqp qpi=22 qpp=24 b-frames=0 key-int-max=120", // untranslated
        most: 4096,
    },
    Encoder {
        name: "va-low-power",
        chain: "videocrop name=crop ! vapostproc add-borders=true ! capsfilter name=size caps=\"video/x-raw(memory:VAMemory),format=NV12\" !
                vah264lpenc rate-control=cqp qpi=22 qpp=24 b-frames=0 key-int-max=120", // untranslated
        most: 4096,
    },
    Encoder {
        name: "nvidia",
        chain: "videocrop name=crop ! videoconvertscale add-borders=true ! capsfilter name=size caps=\"video/x-raw,format=NV12\" !
                nvh264enc rc-mode=constqp qp-const=23 zerolatency=true gop-size=120", // untranslated
        most: 4096,
    },
];

pub fn software() -> Encoder {
    Encoder {
        name: "software",
        chain: "videocrop name=crop ! videoconvertscale add-borders=true ! capsfilter name=size caps=\"video/x-raw,format=I420\" !
                x264enc speed-preset=ultrafast tune=zerolatency pass=qual quantizer=23", // untranslated
        most: i32::MAX,
    }
}

/// Compresses a few test frames, like the real ones.
fn works(e: &Encoder) -> bool {
    let run = || -> Option<bool> {
        let p = gst::parse::launch(&format!(
            "videotestsrc num-buffers=8 ! video/x-raw,format=BGRx,width=1280,height=720,framerate=60/1 ! {} ! h264parse ! video/x-h264,stream-format=avc ! fakesink", // untranslated
            e.chain
        ))
        .ok()?;
        p.set_state(gst::State::Playing).ok()?;
        let end = p.bus()?.timed_pop_filtered(
            gst::ClockTime::from_seconds(2),
            &[gst::MessageType::Eos, gst::MessageType::Error],
        );
        let _ = p.set_state(gst::State::Null);
        Some(end.is_some_and(|m| m.type_() == gst::MessageType::Eos))
    };
    run().unwrap_or(false)
}

/// `nakar record encoder`: says which card works. Apart, because a broken driver takes the whole process with it.
pub fn probe() -> i32 {
    if gst::init().is_err() {
        return 1;
    }
    let found = CARDS
        .iter()
        .find(|e| works(e))
        .map_or("software", |e| e.name);
    println!("{found}");
    0
}

fn ask() -> Option<String> {
    let mut child = Command::new(std::env::current_exe().ok()?)
        .args(["record", "encoder"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let limit = Instant::now() + Duration::from_secs(5);
    while child.try_wait().ok()?.is_none() {
        if Instant::now() > limit {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        thread::sleep(Duration::from_millis(15));
    }
    let out = child.wait_with_output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).trim().into())
}

/// `NAKAR_ENCODER` skips the search: `software`, `va`, `va-low-power` or `nvidia`.
pub fn choose() -> Encoder {
    let name = std::env::var("NAKAR_ENCODER")
        .ok()
        .filter(|n| !n.is_empty())
        .or_else(ask)
        .unwrap_or_default();
    CARDS
        .into_iter()
        .find(|e| e.name == name)
        .unwrap_or_else(software)
}
