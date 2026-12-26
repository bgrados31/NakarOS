#!/usr/bin/env python3
"""Draws the map of the installer: a point of land in each cell, and which time zone it belongs to. Run it only to change the map.

make.py COUNTRIES.geojson [zone.tab]      Needs pillow and shapely. The countries are those of Natural Earth, public domain:
https://github.com/nvkelso/natural-earth-vector (geojson/ne_50m_admin_0_countries.geojson)

world.png: one pixel per cell. Red and green, the number of its zone in Zones.js (0: sea); blue, the number of its country.
Each point of a country is given to its nearest city of those with a time zone, which is close enough at this size.
"""
import json, math, re, sys
from pathlib import Path
from PIL import Image
from shapely.geometry import Point, shape
from shapely.strtree import STRtree

STEP, NORTH, SOUTH = 2, 80, -58          # degrees per cell, and where the map ends
here = Path(__file__).parent


def degrees(t):
    m = re.fullmatch(r"([+-])(\d{2,3})(\d\d)(\d\d)?", t)
    return (1 if m[1] == "+" else -1) * (int(m[2]) + int(m[3]) / 60 + int(m[4] or 0) / 3600)


def far(a, b):
    """Along the sphere: near the poles a degree of longitude is short."""
    (x, y), (u, v) = [(math.radians(p), math.radians(q)) for p, q in (a, b)]
    return math.acos(max(-1, min(1, math.sin(y) * math.sin(v) + math.cos(y) * math.cos(v) * math.cos(x - u))))


zones = []
for l in Path(sys.argv[2] if len(sys.argv) > 2 else "/etc/zoneinfo/zone.tab").read_text().splitlines():
    if l.startswith("#"): continue
    code, at, name = l.split("\t")[:3]
    lat, lon = re.fullmatch(r"([+-]\d+)([+-]\d+)", at).groups()
    zones.append((name.strip(), code, degrees(lon), degrees(lat)))
zones.sort()
codes = sorted({z[1] for z in zones})
of = {c: [i for i, z in enumerate(zones) if z[1] == c] for c in codes}

lands = []
for f in json.load(open(sys.argv[1]))["features"]:
    p = f["properties"]; c = next((p[k] for k in ("ISO_A2_EH", "ISO_A2", "WB_A2") if p.get(k) in of), None)
    if c != "AQ": lands.append((shape(f["geometry"]), c))
tree = STRtree([g for g, _ in lands])
wide, high = 360 // STEP, (NORTH - SOUTH) // STEP
image = Image.new("RGB", (wide, high))
for y in range(high):
    for x in range(wide):
        lon, lat = -180 + (x + .5) * STEP, NORTH - (y + .5) * STEP
        # land if any of a few points of the cell is: thin countries and islands are not lost
        found = None
        for dx, dy in ((0, 0), (-.3, 0), (.3, 0), (0, -.3), (0, .3)):
            at = Point(lon + dx * STEP, lat + dy * STEP)
            found = next((i for i in tree.query(at) if lands[i][0].contains(at)), None)
            if found is not None: break
        if found is None: continue
        c = lands[found][1]; near = min(of.get(c) or range(len(zones)), key=lambda i: far((lon, lat), zones[i][2:]))
        n = near + 1; image.putpixel((x, y), (n >> 8, n & 255, codes.index(zones[near][1]) + 1))
image.save(here / "world.png", optimize=True)
(here / "Zones.js").write_text(".pragma library\n// Made by make.py: the zones and countries that world.png numbers, from 1\n"
    f"const step = {STEP}, north = {NORTH}, south = {SOUTH}\nconst zones = {json.dumps([z[0] for z in zones], separators=(',', ':'))}\nconst countries = {json.dumps(codes, separators=(',', ':'))}\n")
print(wide, high, len(zones), wide * high - next((n for n, c in image.getcolors(1 << 16) if c == (0, 0, 0)), 0))
