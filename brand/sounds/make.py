#!/usr/bin/env python3
"""NakarOS sounds: made here and royalty-free. Needs numpy and ffmpeg.
Usage: python3 brand/sounds/make.py      Writes base/sounds/*.ogg

So they can be heard all day: a single voice, one or two notes, almost no echo, between 220 and 1800 Hz, and well below peak.
Notifications are glass and Nako is a droplet (same as `rust/voice/src/chat.rs`)."""
import pathlib, subprocess
import numpy as np

HZ = 48000
OUTSIDE = pathlib.Path(__file__).parent / "../../base/sounds"
NOTE = {"mi4": 329.63, "fa#4": 369.99, "la4": 440.0, "si4": 493.88, "re5": 587.33, "mi5": 659.26}


def curve(x):
    """From 0 to 1 without sharp corners: a straight edge makes a click."""
    return np.sin(np.pi / 2 * np.clip(x, 0, 1)) ** 2


def crystal(f, lasts=1.1):
    """A glass rim rubbed with a finger."""
    t = np.arange(int(HZ * lasts)) / HZ
    return (np.sin(2 * np.pi * f * t) * np.exp(-t * 4.2) + 0.05 * np.sin(4 * np.pi * f * t) * np.exp(-t * 9)) * curve(t / 0.022) * curve((lasts - t) / 0.4)


def drop(f, lasts=0.34):
    """A droplet in water: the note slides up slightly and fades right away."""
    t = np.arange(int(HZ * lasts)) / HZ
    return np.sin(2 * np.pi * np.cumsum(f * (0.86 + 0.16 * (1 - np.exp(-t * 30)))) / HZ) * np.exp(-t * 15) * curve(t / 0.014) * curve((lasts - t) / 0.12)


def touch(voice, *notes):
    """notes: (start second, note, strength)."""
    hits = [(int(HZ * when), strength * voice(NOTE[note])) for when, note, strength in notes]
    track = np.zeros(max(i + len(g) for i, g in hits) + HZ // 10)
    for i, g in hits:
        track[i : i + len(g)] += g
    room = track.copy()      # a hint of room, nothing more
    for delay, howmuch in ((0.031, 0.07), (0.053, 0.045)):
        i = int(HZ * delay)
        room[i:] += howmuch * track[:-i]
    return room


def strength(x):
    """How loud it sounds to the ear (A-weighting) in its loudest tenth of a second."""
    f = np.maximum(np.fft.rfftfreq(len(x), 1 / HZ), 1)
    a = 1.2589 * 12194**2 * f**4 / ((f**2 + 20.6**2) * np.sqrt((f**2 + 107.7**2) * (f**2 + 737.9**2)) * (f**2 + 12194**2))
    return np.sqrt(np.convolve(np.fft.irfft(np.fft.rfft(x) * a, len(x)) ** 2, np.ones(HZ // 10) / (HZ // 10), "same").max())


def sand(grazes, plof=(), total=1.6, grains=90):
    """Beach sand: soft brushes (when, duration, strength), grains falling after each one, and, if needed, a deep "plop" (when, strength)."""
    chance = np.random.default_rng(7)
    n = int(HZ * total)
    track = np.zeros(n)
    noise = np.fft.rfft(chance.standard_normal(n))
    hz = np.fft.rfftfreq(n, 1 / HZ)
    # noise biased toward low rather than high, like wet sand
    blow = np.fft.irfft(noise * np.exp(-(((hz - 520) / 420) ** 2)), n) + 0.35 * np.fft.irfft(noise * np.exp(-(((hz - 1500) / 700) ** 2)), n)
    blow /= np.abs(blow).max()
    for when, lasts, strength in grazes:
        i, m = int(HZ * when), int(HZ * lasts)
        t = np.arange(m) / m
        track[i : i + m] += strength * blow[i : i + m] * np.sin(np.pi * t**0.55) ** 2
        for g in chance.integers(i + m // 4, min(n - 700, i + m + int(HZ * 0.16)), int(grains * strength / len(grazes))):
            k = np.arange(600) / HZ
            track[g : g + 600] += chance.uniform(0.02, 0.09) * np.sin(2 * np.pi * chance.uniform(900, 2300) * k) * np.exp(-k * 700) * np.minimum(1, k / 0.0015)
    for when, strength in plof:
        i = int(HZ * when)
        t = np.arange(int(HZ * 0.16)) / HZ
        phase = 2 * np.pi * np.cumsum(190 * (0.52 ** (t / 0.16))) / HZ
        track[i : i + len(t)] += strength * np.sin(phase) * np.exp(-t * 20) * np.minimum(1, t / 0.006)
    return track


def sea(total=5.4):
    """A small wave that rolls in, breaks softly, and pulls back."""
    chance = np.random.default_rng(11)
    n = int(HZ * total)
    t = np.arange(n) / HZ
    hz = np.fft.rfftfreq(n, 1 / HZ)
    noise = np.fft.rfft(chance.standard_normal(n))
    band = lambda center, width: (lambda x: x / np.abs(x).max())(np.fft.irfft(noise * np.exp(-(((hz - center) / width) ** 2)), n))
    arrives = np.clip(t / 2.1, 0, 1) ** 2 * np.exp(-np.clip(t - 2.1, 0, None) * 1.1)
    breaks = np.clip((t - 0.9) / 1.4, 0, 1) ** 2 * np.exp(-np.clip(t - 2.3, 0, None) * 1.5)
    returns = np.clip((t - 2.4) / 1.0, 0, 1) * np.exp(-np.clip(t - 3.4, 0, None) * 1.4)
    sway = 1 + 0.18 * np.sin(2 * np.pi * 0.9 * t) + 0.10 * np.sin(2 * np.pi * 2.3 * t + 1)
    x = (band(190, 170) * arrives + 0.55 * band(620, 380) * breaks + 0.16 * band(1500, 600) * returns) * sway
    return x * np.clip((total - t) / 1.2, 0, 1) ** 2


AWAKE = [(0, "fa#4", 0.6), (0.3, "la4", 0.7), (0.6, "re5", 0.8)]
SOUNDS = {  # the track and how loud it sounds
    # notifications, each kind with its contour: a message asks, a finished task resolves, and an error drops
    "notice": (touch(crystal, (0, "la4", 0.7), (0.20, "si4", 0.6)), 0.036),
    "message": (touch(crystal, (0, "la4", 0.7), (0.20, "re5", 0.75)), 0.040),
    "done": (touch(crystal, (0, "fa#4", 0.65), (0.17, "la4", 0.75)), 0.037),
    "error": (touch(crystal, (0, "la4", 0.65), (0.22, "mi4", 0.65)), 0.035),
    # these two must be heard from another room: louder, but just as clean, and starting softly
    "timer": (touch(crystal, (0, "la4", 0.6), (0.26, "re5", 0.65), (1.4, "la4", 0.8), (1.66, "re5", 0.85)), 0.075),
    "alarm": (touch(crystal, *((c + i * 1.7, n, f * (0.5 + 0.25 * i)) for i in range(3) for c, n, f in AWAKE)), 0.11),
    # when advancing through the tour
    "step": (touch(drop, (0, "la4", 1)), 0.016),
    # what Nako does: pop up, leave, get tapped, get dizzy, laugh, get startled, and start listening
    "nako-leaves": (touch(drop, (0, "fa#4", 0.7), (0.14, "la4", 0.8)), 0.028),
    "nako-enters": (touch(drop, (0, "la4", 0.8), (0.14, "fa#4", 0.7)), 0.024),
    "nako-tap": (touch(drop, (0, "si4", 1)), 0.024),
    "nako-dizziness": (touch(drop, (0, "si4", 0.8), (0.19, "la4", 0.75), (0.40, "fa#4", 0.7), (0.63, "mi4", 0.7)), 0.026),
    "nako-laughter": (touch(drop, (0, "la4", 0.7), (0.13, "re5", 0.8), (0.26, "si4", 0.7)), 0.026),
    "nako-fright": (touch(drop, (0, "mi4", 0.6), (0.09, "mi5", 0.8)), 0.028),
    "nako1": (touch(drop, (0, "la4", 0.7), (0.15, "re5", 0.8)), 0.030),
    # Sand timings match the "dig" and "emerge" gestures in Nako.qml, at the speed they play (1.25)
    "nako-sinks": (sand([(0.17, 0.20, 0.8), (0.35, 0.20, 0.9), (0.53, 0.22, 1.0), (1.0, 0.24, 0.7)], [(1.05, 0.9)], 1.4), 0.018),
    "nako-sprouts": (sand([(0.0, 0.26, 0.45), (0.80, 0.30, 1.0), (1.18, 0.20, 0.4)], [(0.24, 0.45), (0.82, 0.8)], 1.6), 0.018),
    "nako-wave": (sea(), 0.020),
}

OUTSIDE.mkdir(exist_ok=True)
for name, (track, height) in SOUNDS.items():
    track = track * height / strength(track)
    assert np.abs(track).max() < 0.5, name
    raw = (track * 32767).astype("<i2").tobytes()
    print(f"{name:13} {len(track) / HZ:.1f} s   peak {20 * np.log10(np.abs(track).max()):.0f} dB")
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-f", "s16le", "-ar", str(HZ), "-ac", "1", "-i", "-", "-map_metadata", "-1", "-fflags", "+bitexact", "-c:a", "libvorbis", "-q:a", "4", str(OUTSIDE / f"{name}.ogg")], input=raw, check=True)
