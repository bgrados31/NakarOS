//! One recording per process. KWin and GStreamer notify changes via events.
mod encoder;
mod kwin;
mod pause;
use anyhow::{Context, Result, bail, ensure};
use gstreamer::{self as gst, glib, prelude::*};
use nakar_language::t;
use serde_json::{Value, json};
use signal_hook::iterator::Signals;
use std::{
    fs,
    io::{self, Write},
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc::{self, Sender},
    thread,
    time::Duration,
};

const KEY: gst::ClockTime = gst::ClockTime::from_seconds(2);

enum Event {
    Serial(u64),
    First,
    Pause,
    Stop,
    End,
    Error(anyhow::Error),
}

fn emit(message: Value) {
    let _ = writeln!(io::stdout().lock(), "{message}");
}

fn watch(tx: Sender<Event>) -> Result<()> {
    let parent = unsafe { libc::getppid() };
    ensure!(parent > 1, t("Recording has no parent process"));
    let mut signals = Signals::new([libc::SIGTERM, libc::SIGINT, libc::SIGUSR1])?;
    if unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) } != 0 {
        return Err(io::Error::last_os_error().into());
    }
    ensure!(
        unsafe { libc::getppid() } == parent,
        t("Recording cancelled")
    );
    thread::spawn(move || {
        for signal in signals.forever() {
            let _ = tx.send(match signal {
                libc::SIGUSR1 => Event::Pause,
                _ => Event::Stop,
            });
        }
    });
    Ok(())
}

/// The recording controls are on the screen, but not in the video. KWin does not tell scripts the name of a panel,
/// so it is known by its place and height: the ones of `base/RecordHud.qml`, or those a theme says (`NAKAR_CONTROLS`, "Y,HEIGHT").
/// The script stays for the whole session.
fn hide_controls() -> Result<()> {
    const SCRIPT: &str = r#"const hide = w => { if (w.skipTaskbar && !w.caption && w.y == Y && w.height == HEIGHT) w.excludeFromCapture = true }
workspace.windowList().forEach(hide)
workspace.windowAdded.connect(hide)
"#; // untranslated
    let (y, height) = place(&std::env::var("NAKAR_CONTROLS").unwrap_or_default());
    let name = format!("nakar-recording-{y}-{height}"); // untranslated
    let script = glib::user_runtime_dir().join(format!("{name}.js"));
    fs::write(
        &script,
        SCRIPT
            .replace("HEIGHT", &height.to_string())
            .replace("== Y", &format!("== {y}")),
    )?;
    let call = |extra: &[&str]| {
        Command::new("busctl")
            .args([
                "--user",
                "--timeout=2",
                "call",
                "org.kde.KWin",
                "/Scripting",
            ])
            .args(["org.kde.kwin.Scripting"])
            .args(extra)
            .output()
    };
    let path = script.to_string_lossy();
    call(&["loadScript", "ss", &path, &name])?; // untranslated
    call(&["start"])?;
    Ok(())
}

/// Where the controls are, from "Y,HEIGHT"; without it, the pill of the base.
fn place(text: &str) -> (i32, i32) {
    text.split_once(',')
        .and_then(|(y, height)| Some((y.parse().ok()?, height.parse().ok()?)))
        .unwrap_or((64, 47))
}

fn file() -> Result<PathBuf> {
    let house = glib::home_dir();
    let folder = glib::user_special_dir(glib::UserDirectory::Videos)
        .filter(|d| d.is_absolute() && d != &house)
        .unwrap_or_else(|| house.join("Videos"))
        .join("Grabaciones");
    fs::create_dir_all(&folder)?;
    let date = glib::DateTime::now_local()?.format("%Y-%m-%d-%H%M%S")?;
    let (_, path) = tempfile::Builder::new()
        .prefix(&format!("Grabacion-{date}-"))
        .suffix(".mp4")
        .tempfile_in(folder)?
        .keep()?;
    Ok(path)
}

/// What is heard: the machine, the microphone, or both mixed together.
fn sound(machine: bool, microphone: bool) -> String {
    let from = |device: &str, to: &str| {
        format!(
            "pulsesrc device={device} client-name=NakarOS ! audioconvert ! audioresample ! audio/x-raw,format=S16LE,rate=48000,channels=2 ! {to} " // untranslated
        )
    };
    let end = "identity name=heard ! voaacenc bitrate=160000 ! aacparse ! queue ! mux."; // untranslated
    match (machine, microphone) {
        (false, false) => String::new(),
        (true, false) => from("@DEFAULT_MONITOR@", end),
        (false, true) => from("@DEFAULT_SOURCE@", end),
        (true, true) => format!(
            "audiomixer name=both ! audio/x-raw,format=S16LE,rate=48000,channels=2 ! {end} {}{}", // untranslated
            from("@DEFAULT_MONITOR@", "queue ! both."),
            from("@DEFAULT_SOURCE@", "queue ! both."),
        ),
    }
}

/// The size of the video: even, as H.264 needs, and within what the graphics card can take.
fn size(width: i32, height: i32, most: i32) -> (i32, i32) {
    let long = width.max(height).max(1);
    let fit = |n: i32| {
        let n = if long > most {
            (i64::from(n) * i64::from(most) / i64::from(long)) as i32
        } else {
            n
        };
        (n - n % 2).max(2)
    };
    (fit(width), fit(height))
}

fn pipe(
    serial: u64,
    path: &Path,
    sound: &str,
    encoder: &encoder::Encoder,
    cut: &pause::Cut,
    tx: Sender<Event>,
) -> Result<gst::Pipeline> {
    // The index is written as it goes and tidied up at the end: if the power goes out, the video can still be opened.
    let pipeline = gst::parse::launch(&format!(
        // untranslated
        "pipewiresrc target-object={serial} keepalive-time=200 resend-last=true !
         videorate name=rate drop-only=true max-rate=60 ! {} ! h264parse ! video/x-h264,stream-format=avc !
         queue ! mp4mux name=mux fragment-duration=1000 fragment-mode=first-moov-then-finalise !
         filesink name=file sync=false buffer-mode=unbuffered {sound}",
        encoder.chain
    ))?
    .downcast::<gst::Pipeline>()
    .map_err(|_| anyhow::anyhow!("GStreamer"))?;
    pipeline
        .by_name("file")
        .unwrap()
        .set_property("location", path);
    let crop = pipeline.by_name("crop").unwrap();
    let frame = pipeline.by_name("size").unwrap();
    let entry = crop.static_pad("sink").unwrap();
    cut.on(&entry);
    if let Some(heard) = pipeline.by_name("heard") {
        cut.on(&heard.static_pad("sink").unwrap());
    }
    // The first picture sets the size. If a window changes afterwards, it is fitted inside.
    let most = encoder.most;
    let mut set = false;
    let mut caps = frame.property::<gst::Caps>("caps");
    let first = std::sync::Mutex::new(move |width: i32, height: i32| {
        crop.set_property("right", width % 2);
        crop.set_property("bottom", height % 2);
        if !set {
            set = true;
            let (w, h) = size(width, height, most);
            let c = caps.make_mut();
            c.set("width", w);
            c.set("height", h);
            c.set("pixel-aspect-ratio", gst::Fraction::new(1, 1));
            frame.set_property("caps", &caps);
        }
    });
    // A whole picture every two seconds, even if nothing moves: that is where a piece ends and reaches the disk
    let next = std::sync::Mutex::new(KEY);
    entry.add_probe(gst::PadProbeType::BUFFER, move |pad, info| {
        let mut next = next.lock().unwrap();
        if let Some(at) = info.buffer().and_then(|b| b.pts())
            && at >= *next
        {
            *next = at + KEY;
            let whole = gst::Structure::builder("GstForceKeyUnit").build(); // untranslated
            if let Some(peer) = pad.parent_element().and_then(|e| e.static_pad("src")) {
                peer.push_event(gst::event::CustomDownstream::new(whole));
            }
        }
        gst::PadProbeReturn::Ok
    });
    entry.add_probe(gst::PadProbeType::EVENT_DOWNSTREAM, move |_, info| {
        if let Some(gst::EventView::Caps(c)) = info.event().map(|e| e.view())
            && let Some(s) = c.caps().structure(0)
            && let (Ok(w), Ok(h)) = (s.get::<i32>("width"), s.get::<i32>("height"))
        {
            first.lock().unwrap()(w, h);
        }
        gst::PadProbeReturn::Ok
    });
    let start = tx.clone();
    // Counted from the first picture that comes in: a graphics card keeps a few before giving any back
    entry.add_probe(gst::PadProbeType::BUFFER, move |_, _| {
        let _ = start.send(Event::First);
        gst::PadProbeReturn::Remove
    });
    pipeline.bus().unwrap().set_sync_handler(move |_, m| {
        match m.view() {
            gst::MessageView::Error(e) => {
                let _ = tx.send(Event::Error(anyhow::anyhow!(
                    "{} {:?}",
                    e.error(),
                    e.debug()
                )));
            }
            gst::MessageView::Eos(_) => {
                let _ = tx.send(Event::End);
            }
            _ => (),
        }
        gst::BusSyncReply::Drop
    });
    Ok(pipeline)
}

fn validate(path: &Path, sound: bool) -> Result<()> {
    let mut cmd = Command::new("ffprobe");
    let parent = std::process::id();
    unsafe {
        cmd.pre_exec(move || {
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0
                || libc::getppid() as u32 != parent
            {
                return Err(io::Error::from_raw_os_error(libc::ECANCELED));
            }
            Ok(())
        });
    }
    let output = cmd
        .args([
            "-v",
            "error",
            "-read_intervals",
            "%+#32",
            "-show_entries",
            "stream=codec_name,pix_fmt:frame=media_type:format=duration",
            "-of",
            "json",
        ])
        .arg(path)
        .output()?;
    ensure!(
        output.status.success() && output.stderr.is_empty(),
        "ffprobe: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let data: Value = serde_json::from_slice(&output.stdout)?;
    let tracks = data["streams"].as_array().context(t("No audio tracks"))?;
    let frames = data["frames"].as_array().context(t("No frames"))?;
    ensure!(
        frames.iter().any(|f| f["media_type"] == "video")
            && tracks
                .iter()
                .any(|s| s["codec_name"] == "h264" && s["pix_fmt"] == "yuv420p")
            && (!sound || tracks.iter().any(|s| s["codec_name"] == "aac"))
            && data["format"]["duration"]
                .as_str()
                .is_some_and(|d| d.parse::<f64>().is_ok_and(|t| t > 0.0)),
        t("Incomplete video")
    );
    Ok(())
}

fn record(args: &[String], path: &mut PathBuf) -> Result<()> {
    let (tx, rx) = mpsc::channel();
    watch(tx.clone()).context(t("Couldn't watch parent process"))?;
    let (screen, geometry, audio, microphone) = match args {
        [s, g, a] => (s, g, a, "false"),
        [s, g, a, m] => (s, g, a, m.as_str()),
        _ => bail!("Usage: nakar record SCREEN GEOMETRY|window=ID true|false [true|false]"),
    };
    let wanted = |s: &str| s.parse::<bool>().context(t("Invalid audio setting"));
    let (machine, microphone) = (wanted(audio)?, wanted(microphone)?);
    let sounds = machine || microphone;
    let choice = thread::spawn(encoder::choose);
    let _ = hide_controls();
    let (name, region, channel) = (screen.clone(), geometry.clone(), tx.clone());
    thread::spawn(move || {
        if let Err(e) = kwin::connect(&name, &region, channel.clone()) {
            let _ = channel.send(Event::Error(
                e.context(t("Couldn't capture the screen or area")),
            ));
        }
    });
    let deadline = Duration::from_secs(15);
    let serial = match rx
        .recv_timeout(deadline)
        .context(t("KWin didn't respond"))?
    {
        Event::Serial(n) => n,
        Event::Error(e) => return Err(e),
        _ => bail!("{}", t("Recording cancelled")),
    };
    *path = file().context(t("Couldn't create the video file"))?;
    let encoder = choice.join().unwrap_or_else(|_| encoder::software());
    gst::init()?;
    let cut = pause::Cut::default();
    let pipeline = pipe(
        serial,
        path,
        &sound(machine, microphone),
        &encoder,
        &cut,
        tx,
    )
    .context(t("Couldn't set up video or audio"))?;
    let result = (|| -> Result<()> {
        pipeline.set_state(gst::State::Playing)?;
        let mut recording = false;
        let mut stopping = false;
        loop {
            let event = if recording && !stopping {
                rx.recv()?
            } else {
                rx.recv_timeout(deadline)?
            };
            match event {
                Event::First if !stopping => {
                    recording = true;
                    emit(json!({"phase":"recording","path":path,"encoder":encoder.name}));
                }
                Event::Pause if recording && !stopping => {
                    let now = pipeline.current_running_time().context("GStreamer")?;
                    emit(json!({"phase": if cut.toggle(now) { "paused" } else { "resumed" }}));
                }
                Event::Pause => (),
                // A window that closes can say so twice
                Event::Stop | Event::Error(_) if stopping => (),
                Event::Stop => {
                    ensure!(recording, t("Recording cancelled"));
                    stopping = true;
                    ensure!(
                        pipeline.send_event(gst::event::Eos::new()),
                        t("Couldn't finish")
                    );
                    // Without its window, the source no longer passes the ending on
                    if geometry.starts_with("window=")
                        && let Some(rate) = pipeline.by_name("rate")
                    {
                        rate.static_pad("sink")
                            .unwrap()
                            .send_event(gst::event::Eos::new());
                    }
                }
                Event::End if stopping => return Ok(()),
                Event::Error(e) => return Err(e),
                _ => bail!("{}", t("Capture interrupted")),
            }
        }
    })();
    pipeline
        .set_state(gst::State::Null)
        .context(t("Couldn't close the video"))?;
    result.context(t("Couldn't finish recording. Check your display or audio."))?;
    validate(path, sounds).context(t("Couldn't verify the video"))
}

pub fn main(args: &[String]) -> i32 {
    if args == ["encoder"] {
        return encoder::probe();
    }
    let mut path = PathBuf::new();
    match record(args, &mut path) {
        Ok(()) => {
            emit(json!({"phase":"saved","path":path}));
            0
        }
        Err(e) => {
            eprintln!("{e:#}");
            if path.metadata().is_ok_and(|m| m.len() == 0) {
                let _ = fs::remove_file(&path);
            }
            emit(json!({"phase":"error","detail":e.to_string(),"path":path}));
            1
        }
    }
}

#[test]
fn sizes() {
    assert_eq!(size(1201, 901, i32::MAX), (1200, 900));
    assert_eq!(size(5120, 1440, 4096), (4096, 1152));
    assert_eq!(size(1, 1, 4096), (2, 2));
}

#[cfg(test)]
mod tests {
    use super::place;

    #[test]
    fn the_controls_are_where_the_theme_says() {
        assert_eq!(place("212,32"), (212, 32));
        assert_eq!(place(""), (64, 47));
        assert_eq!(place("212"), (64, 47));
    }
}
