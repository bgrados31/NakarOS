"""NakarOS wallpapers: sheets of nacre and, optionally, the word in glass. Original artwork.
Usage: nacre.py OUTPUT.jpg [--word] [--night] [--base IMAGE] [--width 3840 --height 2400]"""
import argparse
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

a = argparse.ArgumentParser()
a.add_argument("output"); a.add_argument("--word", action="store_true"); a.add_argument("--night", action="store_true")
a.add_argument("--base"); a.add_argument("--width", type=int, default=3840); a.add_argument("--height", type=int, default=2400)
a = a.parse_args()
W, H = a.width, a.height
hexa = lambda s: np.array([int(s[i:i + 2], 16) for i in (0, 2, 4)], np.float32) / 255


def ramp(t, colors):
    t = np.mod(t, 1) * len(colors)
    i = t.astype(int) % len(colors)
    f = t - np.floor(t); f = (f * f * (3 - 2 * f))[..., None]
    c = np.stack(colors)
    return c[i] * (1 - f) + c[(i + 1) % len(colors)] * f


def nacre():
    y, x = np.mgrid[0:H, 0:W].astype(np.float32) / H
    # Broad folds: one wave warps the next
    u = x * .82 + y * .57
    v = -x * .57 + y * .82
    q = .16 * np.sin(2.6 * v + 1.1) + .09 * np.sin(4.4 * u - 2.1 * v + .4)
    r = .11 * np.sin(3.3 * (u + q) + 3.7 * v)
    field = (v + q + r) * 4.3 + .55 * np.sin(1.7 * u + 2.2 * q)
    layer = np.floor(field); f = field - layer                  # overlapping sheets
    gy, gx = np.gradient(field, 1 / H)
    ang = np.arctan2(gy, gx)
    day = [hexa(c) for c in ("eff8f5", "ffe9da", "ffb294", "f7dbe4", "dfd6fb", "e2f4f1", "7fd3cd", "e4f6f1")]
    night = [hexa(c) for c in ("07222e", "0c4a5b", "1f9c9c", "123a55", "4a4b8c", "b06a92", "e0745c", "0b2f3d")]
    # Color comes from the sheet angle, like a thin film
    phase = ang * .27 + layer * .115 + f * .30 + .16 * np.sin(2.1 * u + 1.3)
    img = ramp(phase, night if a.night else day)
    silk = .5 + .5 * np.sin(ang * 3 + f * 3.4 + 1.5 * u)
    img = img * (.90 + .13 * silk[..., None])
    lip = np.exp(-f / .028)[..., None]                      # lit edge
    shadow = np.exp(-(1 - f) / .13)[..., None]                # the sheet on top blocks the light
    img = np.clip(img, .001, 1) ** (1 + shadow * (.75 if a.night else .80))
    img += lip * (.30 if a.night else .42) * (1 - img)
    thin = np.sin(f * 46 + 3 * q)[..., None]                 # growth lines
    img += thin * .005
    return np.clip(img, 0, 1).astype(np.float32)


def soft(m, s):
    return np.asarray(Image.fromarray((m * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(s)), np.float32) / 255


def word(img):
    e = H / 2400
    font_path = Path(__file__).parent.parent / "themes/tide/fonts/Nakar.ttf"
    m = Image.new("L", (W, H)); d = ImageDraw.Draw(m)
    f = ImageFont.truetype(str(font_path), int(620 * e))
    c = d.textbbox((0, 0), "NakarOS", font=f)
    d.text(((W - c[2] - c[0]) / 2, (H - c[3] - c[1]) / 2), "NakarOS", fill=255, font=f)
    m = np.asarray(m, np.float32) / 255
    height = np.clip((soft(m, 9 * e) - .5) * 2, 0, 1) * .5 + np.clip((soft(m, 4 * e) - .5) * 2, 0, 1) * .5
    height = soft(height, 2 * e)
    gy, gx = np.gradient(height)
    n = np.hypot(gx, gy) + 1e-6
    strength = np.clip(n * 20 * e, 0, 1)
    nx, ny = gx / n, gy / n
    yy, xx = np.mgrid[0:H, 0:W]
    blurred = np.asarray(Image.fromarray((img * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(9 * e)), np.float32) / 255
    inside = np.zeros_like(img)
    for k, bend in enumerate((150, 166, 184)):                 # each color bends differently
        sx = np.clip(xx + nx * strength * bend * e, 0, W - 1).astype(int); sy = np.clip(yy + ny * strength * bend * e, 0, H - 1).astype(int)
        inside[..., k] = blurred[sy, sx, k]
    gray = inside.mean(-1, keepdims=True)
    inside = np.clip(gray + (inside - gray) * 1.5, .001, 1)
    # At night, milky glass; by day, deep glass with iridescent edges. So the word stays fully readable.
    rim = strength[..., None]
    if a.night: inside = inside + (1 - inside) * (.62 - .30 * rim)
    else: inside = inside ** 1.5 * (.16 + .62 * rim) + hexa("07262f") * (.84 - .62 * rim)
    lighting = -(nx * -.55 + ny * -.83)
    inside += (strength * np.clip(lighting, 0, 1) ** 1.5 * .85 + strength * np.clip(-lighting, 0, 1) ** 3 * .35)[..., None]
    s = np.roll(soft(m, 26 * e), int(20 * e), 0)[..., None] * (1 - m[..., None])
    outside = img * (1 - s * .55 * (1 - hexa("07262f")))
    M = m[..., None]
    return outside * (1 - M) + np.clip(inside, 0, 1) * M


img = np.asarray(Image.open(a.base).convert("RGB").resize((W, H), Image.LANCZOS), np.float32) / 255 if a.base else nacre()
if a.word: img = word(img)
img = img + np.random.default_rng(3).normal(0, .005, (H, W, 1)).astype(np.float32)
Image.fromarray((np.clip(img, 0, 1) * 255 + .5).astype(np.uint8)).save(a.output, quality=93, subsampling=0)
