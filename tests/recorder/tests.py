"""Run only from run.sh, in the virtual session."""
import ctypes
import json
import os
from pathlib import Path
import re
import signal
import subprocess as sp
import sys
import time

import numpy as np

nakar, sample, part = sys.argv[1:]          # part: basic, sound, window, or nothing for all of them
folder = Path.home() / "Mis vídeos" / "Grabaciones"
assert os.environ["PULSE_SERVER"] == f"unix:{Path.home()}/run/pulse/native"
assert sp.check_output(["pactl", "get-default-sink"]).strip() == b"probe"
# Also reap the engine if we kill the process that launched it.
assert ctypes.CDLL(None).prctl(36, 1, 0, 0, 0) == 0  # PR_SET_CHILD_SUBREAPER


def boxes(path):
    data, at, names = path.read_bytes(), 0, []
    while at + 8 <= len(data):
        size, name = int.from_bytes(data[at:at + 4]), data[at + 4:at + 8].decode("latin-1")
        if size == 1:
            size = int.from_bytes(data[at + 8:at + 16])
        names.append(name)
        at += size or len(data)
    return names


def verify(path, size, audio, finished=True):
    assert path.parent == folder
    assert re.fullmatch(r"Grabacion-\d{4}-\d\d-\d\d-\d{6}-.+\.mp4", path.name)
    info = json.loads(sp.check_output([
        "ffprobe", "-v", "error", "-show_streams", "-show_format", "-of", "json", path]))
    tracks = {p["codec_type"]: p for p in info["streams"]}
    v = tracks["video"]
    assert (v["codec_name"], v["pix_fmt"]) == ("h264", "yuv420p")
    assert (v["width"], v["height"]) == size, size
    duration = float(info["format"]["duration"])
    print(f"h264 yuv420p {size[0]}×{size[1]} {duration:.3f} s", flush=True)
    assert 1.0 < duration < 3.0
    ff = ["ffmpeg", "-v", "error", "-i", path]
    rgb = sp.check_output(ff + ["-frames:v", "1", "-pix_fmt", "rgb24", "-f", "rawvideo", "-"])
    image = np.frombuffer(rgb, np.uint8).reshape(size[1], size[0], 3)
    # A finished video keeps its index in one piece, as phones and websites expect
    assert ("moof" not in boxes(path)) == finished, boxes(path)
    if size == (1200, 900):
        if sample:
            sp.run(ff + ["-frames:v", "1", "-y", sample], check=True)
        assert np.allclose(image[30, 30], [25, 52, 103], atol=10), image[30, 30]
        assert np.allclose(image[130, 30], [25, 52, 103], atol=10), "the recording controls are in the video"
        if "NAKAR_CONTROLS" in os.environ:
            assert np.allclose(image[195, 30], [25, 52, 103], atol=10), "the controls of a theme are in the video"
        image = image[150:, 150:]
    assert np.allclose(image[30, 30], [0, 221, 150], atol=10), image[30, 30]
    assert np.allclose(image[120, 180], [253, 112, 33], atol=10), image[120, 180]
    assert ("audio" in tracks) == bool(audio)
    if audio:
        assert tracks["audio"]["codec_name"] == "aac"
        pcm = sp.check_output(ff + ["-vn", "-ac", "1", "-ar", "48000", "-f", "f32le", "-"])
        ripple = np.frombuffer(pcm, "<f4")
        pico = np.argmax(abs(np.fft.rfft(ripple))) * 48000 / len(ripple)
        print(f"AAC {pico:.1f} Hz")
        assert abs(pico - audio) < 2 and np.max(abs(ripple)) > .01


def record(case, region="", audio=False, size=(1200, 900), sources=None):
    print(case, end="  ")
    cmd = [nakar, "record", "Virtual-0", region, *(sources or [str(bool(audio)).lower()])]
    if case == "SIGKILL padre":
        cmd = [sys.executable, "-c", """
import subprocess, sys
p = subprocess.Popen(sys.argv[1:])
print(p.pid, flush=True)
p.wait()
""", *cmd]
    p = sp.Popen(cmd, stdout=sp.PIPE)
    engine = int(p.stdout.readline()) if case == "SIGKILL padre" else p.pid
    start = json.loads(p.stdout.readline())
    assert start["phase"] == "recording", start
    path = Path(start["path"])
    time.sleep(3.2 if case == "SIGKILL motor" else 1.6)      # it is saved in pieces of two seconds
    p.send_signal(getattr(signal, case.split()[0]))
    rest = p.communicate(timeout=8)[0].splitlines()
    if case == "SIGKILL padre":
        assert os.waitpid(engine, 0) == (engine, 0)
    elif case == "SIGKILL motor":
        assert p.returncode == -9 and not rest
        expected_size = path.stat().st_size
        time.sleep(.5)
        assert path.stat().st_size == expected_size
        verify(path, size, audio, finished=False)      # what there was can still be opened
        try:
            os.waitpid(-1, os.WNOHANG)
        except ChildProcessError:
            print("0 children, stable file")
            return
        raise AssertionError("A child process was left behind")
    else:
        assert p.returncode == 0
    assert list(map(json.loads, rest)) == [dict(phase="saved", path=str(path))], rest
    verify(path, size, audio)


def error(case, screen="Virtual-0", region=""):
    p = sp.run([nakar, "record", screen, region, "false"], capture_output=True, timeout=8)
    m = json.loads(p.stdout)
    assert p.returncode and m["phase"] == "error" and m["detail"] and "path" in m
    print(case, p.stderr.decode().strip())

def tone(hz, where):
    return sp.Popen(["ffmpeg", "-v", "error", "-re", "-f", "lavfi", "-i",
                     f"sine=frequency={hz}:sample_rate=48000", "-f", "pulse", "-device", where, "test"])


def loudest(path):
    pcm = sp.check_output(["ffmpeg", "-v", "error", "-i", path, "-vn", "-ac", "1", "-ar", "48000", "-f", "f32le", "-"])
    wave = np.frombuffer(pcm, "<f4")
    spectrum = abs(np.fft.rfft(wave)) / len(wave)
    return lambda hz: spectrum[int((hz - 5) * len(wave) / 48000):int((hz + 5) * len(wave) / 48000)].max()


def begin(region, *sources):
    p = sp.Popen([nakar, "record", "Virtual-0", region, *sources], stdout=sp.PIPE)
    start = json.loads(p.stdout.readline())
    assert start["phase"] == "recording" and start["encoder"] == os.environ["NAKAR_ENCODER"], start
    return p, Path(start["path"])


def saved(p, path):
    rest = [json.loads(x) for x in p.communicate(timeout=8)[0].splitlines()]
    assert p.returncode == 0 and rest == [dict(phase="saved", path=str(path))], rest


def lengths(path):
    info = json.loads(sp.check_output(["ffprobe", "-v", "error", "-show_streams", "-of", "json", path]))
    return {x["codec_type"]: float(x["duration"]) for x in info["streams"]}


if part in ("", "basic"):
    record("SIGINT")
    os.environ["NAKAR_CONTROLS"] = "120,20"      # a theme draws them, somewhere else
    record("SIGINT")
    del os.environ["NAKAR_CONTROLS"]
    record("SIGTERM", "100,100 300x200", size=(450, 300))
    record("SIGKILL padre")
    record("SIGKILL motor")
    error("Pantalla inexistente", "nonexistent")
    error("Invalid geometry", region="1,2 0x40")
    error("Off screen", region="750,50 200x100")
    folder.chmod(0o500)
    try:
        error("Unwritable folder")
    finally:
        folder.chmod(0o700)

if part in ("", "sound"):
    tones = [tone(440, "probe"), tone(1000, "voice")]
    try:
        time.sleep(.5)
        record("SIGINT with audio", "100,100 302x202", 440, (452, 302))
        record("SIGINT with microphone", "100,100 302x202", 1000, (452, 302), ["false", "true"])

        p, path = begin("100,100 300x200", "true", "true")
        time.sleep(1.5)
        p.send_signal(signal.SIGINT)
        saved(p, path)
        heard = loudest(path)
        print("both", heard(440), heard(1000), heard(3000))
        assert min(heard(440), heard(1000)) > 50 * heard(3000)

        # Pausing leaves no gap, and sound and picture still match
        p, path = begin("100,100 300x200", "true")
        time.sleep(1)
        for phase, wait in (("paused", 2), ("resumed", 1), ("paused", 1), ("resumed", .6)):
            p.send_signal(signal.SIGUSR1)
            assert json.loads(p.stdout.readline())["phase"] == phase
            time.sleep(wait)
        p.send_signal(signal.SIGINT)
        saved(p, path)
        long = lengths(path)
        print("paused", long)
        assert all(2.2 < x < 3.2 for x in long.values()) and abs(long["video"] - long["audio"]) < .35, long
        p, path = begin("100,100 300x200", "true")
        time.sleep(.8)
        p.send_signal(signal.SIGUSR1)
        p.stdout.readline()
        time.sleep(.5)
        p.send_signal(signal.SIGTERM)           # stopped while paused
        saved(p, path)
        print("stopped while paused", lengths(path))
    finally:
        for t in tones:
            t.terminate()
            t.wait(timeout=5)

if part in ("", "window"):
    # One window: it moves, changes size and closes
    window = sp.Popen(["quickshell", "-p", str(Path(__file__).with_name("window.qml"))], stdout=sp.PIPE, stderr=sp.STDOUT, text=True)
    for line in window.stdout:
        if found := re.search(r"window ([0-9a-f-]{36}|\{[0-9a-f-]{36}\})", line):
            identity = found[1]
            break

    def ask(what):
        sp.run(["quickshell", "ipc", "-p", str(Path(__file__).with_name("window.qml")), "call", "probe", what], check=True)

    p, path = begin("window=" + identity, "false")
    time.sleep(.8)
    ask("grow")
    time.sleep(1)
    ask("close")                               # and the video is saved on its own
    saved(p, path)
    window.wait(timeout=5)
    info = json.loads(sp.check_output(["ffprobe", "-v", "error", "-show_streams", "-show_format", "-of", "json", path]))
    v = info["streams"][0]
    print("window", v["width"], v["height"], info["format"]["duration"])
    assert v["width"] % 2 == 0 and v["height"] % 2 == 0 and v["width"] < 700
    assert float(info["format"]["duration"]) > 1.2
    error("Window that does not exist", region="window=00000000-0000-0000-0000-000000000000")
