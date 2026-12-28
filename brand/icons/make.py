#!/usr/bin/env python3
"""App icons: the shape and nacre rings of the emblem, one color per app, and the stroke from Strokes.js.
Usage: python3 brand/icons/make.py      Writes brand/icons/org.nakar.*.svg"""
import json, pathlib, re
HERE = pathlib.Path(__file__).parent
STROKES = (HERE / "../../components/Nakar/Parts/Strokes.js").read_text()
APPS = {  # stroke, light, mid, and deep color
    "files": ("folder", "#a9def8", "#4aa3e6", "#1c62b8"), "gallery": ("image", "#ffc3d3", "#ee6f96", "#b5346b"),
    "player": ("play", "#d3c2ff", "#8f6fe6", "#5636ad"), "music": ("music", "#ffcfae", "#ff6b4a", "#cf3a2c"),
    "documents": ("docs", "#aee9e0", "#2fb0a8", "#0a6670"), "packages": ("archive", "#ffe0a0", "#e9a02f", "#a9620c"),
    "store": ("store", "#c0edbb", "#48b56c", "#16703f"), "settings": ("sliders", "#c9d8dd", "#6d8c98", "#2f4d59"),
    "calculator": ("calc", "#c9cdfb", "#6f7ae0", "#3a3f9e"),
    "clock": ("clock", "#ffd9b8", "#f0894f", "#b1461f"),
    "themes": ("palette", "#ffd0e8", "#c78bf0", "#4a7fe0"),
    "capture": ("shot", "#f8c4ea", "#c76ac0", "#7c3190"),
    "terminal": ("terminal", "#9fb4bd", "#3f5a66", "#10262f"),
    "/utilities-terminal": ("terminal", "#9fb4bd", "#3f5a66", "#10262f"),       # third-party ones go into the system icon theme (theme/)
}
BBOX = "M29 0H99A29 29 0 0 1 128 29V99A29 29 0 0 1 99 128H29A29 29 0 0 1 0 99V29A29 29 0 0 1 29 0Z"
for app, (stroke, light, middle, deep) in APPS.items():
    lines = json.loads(re.search(rf"\b{stroke}: (\[[^\]]*\])", STROKES)[1])
    rings = "".join(f'<ellipse cx="-6" cy="138" rx="{34 + 17 * i}" ry="{20 + 17 * i}" transform="rotate(-38 -6 138)" stroke-opacity="{.10 + .02 * i:.2f}"/>' for i in range(8))
    # the body of the drawing is filled light: at 24 pixels, stroke alone is not legible
    body = lines[0].split(" M")[0] if stroke not in ("music", "sliders", "shot", "terminal") else ""
    (HERE / (f"theme/programs{app}.svg" if app[0] == "/" else f"org.nakar.{app}.svg")).write_text(f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
<defs><linearGradient id="f" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{light}"/><stop offset=".48" stop-color="{middle}"/><stop offset="1" stop-color="{deep}"/></linearGradient>
<clipPath id="c"><path d="{BBOX}"/></clipPath></defs>
<path fill="url(#f)" d="{BBOX}"/>
<g clip-path="url(#c)" fill="none" stroke="#fff"><g stroke-width="1.2">{rings}</g><path stroke-width="3" stroke-opacity=".28" d="{BBOX}"/></g>
<g transform="translate(20 20) scale(3.667)" fill="none" stroke="#fff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
{f'<path fill="#fff" fill-opacity=".26" stroke="none" d="{body}"/>' if body else ""}<path d="{lines[0]}"/>{f'<path fill="#fff" stroke="none" d="{lines[1]}"/>' if len(lines) > 1 else ""}</g>
</svg>
''')
