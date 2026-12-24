//! One recording per process. KWin and GStreamer notify changes via events.
mod kwin;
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

enum Event {
    Serial(u64),
    First,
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
    let mut signals = Signals::new([libc::SIGTERM, libc::SIGINT])?;
    if unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) } != 0 {
        return Err(io::Error::last_os_error().into());
    }
    ensure!(
        unsafe { libc::getppid() } == parent,
        t("Recording cancelled")
    );
    thread::spawn(move || {
        if signals.forever().next().is_some() {
            let _ = tx.send(Event::Stop);
        }
    });
    Ok(())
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
        .suffix(".mkv")
        .tempfile_in(folder)?
        .keep()?;
    Ok(path)
}

fn pipe(serial: u64, path: &Path, sound: bool, tx: Sender<Event>) -> Result<gst::Pipeline> {
    gst::init()?;
    let audio = if sound {
        "pulsesrc device=@DEFAULT_MONITOR@ ! audioconvert ! audioresample ! audio/x-raw,rate=48000,channels=2 ! voaacenc bitrate=160000 ! queue ! mux." // untranslated
    } else {
        ""
    };
    let pipeline = gst::parse::launch(&format!(
        // untranslated
        "pipewiresrc target-object={serial} keepalive-time=200 resend-last=true !
         video/x-raw ! videocrop name=crop ! videoconvert ! video/x-raw,format=I420 !
         x264enc name=video speed-preset=ultrafast tune=zerolatency pass=qual quantizer=23 !
         queue ! matroskamux name=mux ! filesink name=file sync=false {audio}"
    ))?
    .downcast::<gst::Pipeline>()
    .map_err(|_| anyhow::anyhow!("GStreamer"))?;
    pipeline
        .by_name("file")
        .unwrap()
        .set_property("location", path);
    // I420 needs even dimensions, even with fractional scaling.
    let crop = pipeline.by_name("crop").unwrap();
    crop.static_pad("sink").unwrap().add_probe(
        gst::PadProbeType::EVENT_DOWNSTREAM,
        move |_, info| {
            if let Some(gst::EventView::Caps(c)) = info.event().map(|e| e.view()) {
                let s = c.caps().structure(0).unwrap();
                crop.set_property("right", s.get::<i32>("width").unwrap_or(0) % 2);
                crop.set_property("bottom", s.get::<i32>("height").unwrap_or(0) % 2);
                return gst::PadProbeReturn::Remove;
            }
            gst::PadProbeReturn::Ok
        },
    );
    let start = tx.clone();
    pipeline
        .by_name("video")
        .unwrap()
        .static_pad("src")
        .unwrap()
        .add_probe(gst::PadProbeType::BUFFER, move |_, _| {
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
    let [screen, geometry, audio] = args else {
        bail!("Usage: nakar record SCREEN GEOMETRY true|false")
    };
    let sound = audio.parse::<bool>().context(t("Invalid audio setting"))?;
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
    let pipeline = pipe(serial, path, sound, tx).context(t("Couldn't set up video or audio"))?;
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
                    emit(json!({"phase":"recording","path":path}));
                }
                Event::Stop => {
                    ensure!(recording, t("Recording cancelled"));
                    stopping = true;
                    ensure!(
                        pipeline.send_event(gst::event::Eos::new()),
                        t("Couldn't finish")
                    );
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
    validate(path, sound).context(t("Couldn't verify the video"))
}

pub fn main(args: &[String]) -> i32 {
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
