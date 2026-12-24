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

nakar, sample = sys.argv[1:]
folder = Path.home() / "Mis vídeos" / "Grabaciones"
assert os.environ["PULSE_SERVER"] == f"unix:{Path.home()}/run/pulse/native"
assert sp.check_output(["pactl", "get-default-sink"]).strip() == b"probe"
# Also reap the engine if we kill the process that launched it.
assert ctypes.CDLL(None).prctl(36, 1, 0, 0, 0) == 0  # PR_SET_CHILD_SUBREAPER


def verify(path, size, audio):
    assert path.parent == folder
    assert re.fullmatch(r"Grabacion-\d{4}-\d\d-\d\d-\d{6}-.+\.mkv", path.name)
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
    if size == (1200, 900):
        if sample:
            sp.run(ff + ["-frames:v", "1", "-y", sample], check=True)
        assert np.allclose(image[30, 30], [25, 52, 103], atol=10), image[30, 30]
        image = image[150:, 150:]
    assert np.allclose(image[30, 30], [0, 221, 150], atol=10), image[30, 30]
    assert np.allclose(image[120, 180], [253, 112, 33], atol=10), image[120, 180]
    assert ("audio" in tracks) == audio
    if audio:
        assert tracks["audio"]["codec_name"] == "aac"
        pcm = sp.check_output(ff + ["-vn", "-ac", "1", "-ar", "48000", "-f", "f32le", "-"])
        ripple = np.frombuffer(pcm, "<f4")
        pico = np.argmax(abs(np.fft.rfft(ripple))) * 48000 / len(ripple)
        print(f"AAC {pico:.1f} Hz")
        assert abs(pico - 440) < 2 and np.max(abs(ripple)) > .01


def record(case, region="", audio=False, size=(1200, 900)):
    print(case, end="  ")
    cmd = [nakar, "record", "Virtual-0", region, str(audio).lower()]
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
    time.sleep(1.6)
    p.send_signal(getattr(signal, case.split()[0]))
    rest = p.communicate(timeout=8)[0].splitlines()
    if case == "SIGKILL padre":
        assert os.waitpid(engine, 0) == (engine, 0)
    elif case == "SIGKILL motor":
        assert p.returncode == -9 and not rest
        expected_size = path.stat().st_size
        time.sleep(.5)
        assert path.stat().st_size == expected_size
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


record("SIGINT")
record("SIGTERM", "100,100 300x200", size=(450, 300))
record("SIGKILL padre")
record("SIGKILL motor")
tone = sp.Popen(["ffmpeg", "-v", "error", "-re", "-f", "lavfi", "-i",
                 "sine=frequency=440:sample_rate=48000", "-f", "pulse", "probe"])
try:
    record("SIGINT with audio", "100,100 302x202", True, (452, 302))
finally:
    tone.terminate()
    tone.wait(timeout=5)
error("Pantalla inexistente", "nonexistent")
error("Invalid geometry", region="1,2 0x40")
error("Off screen", region="750,50 200x100")
folder.chmod(0o500)
try:
    error("Unwritable folder")
finally:
    folder.chmod(0o700)
