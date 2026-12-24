"""Builds the Nakar font from Gabarito (OFL). Usage: nakar.py OUTPUT.ttf [weight]
Rule: strokes merge where they meet, like glass droplets, and the N matches the emblem."""
import sys
from pathlib import Path
from fontTools.ttLib import TTFont
from fontTools.ttLib.scaleUpem import scale_upem
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from shapely.geometry import Polygon, box
from shapely.affinity import rotate, translate
from shapely.ops import unary_union

output, weight = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 640
source = TTFont(Path(__file__).with_name("Gabarito.ttf"))
instantiateVariableFont(source, {"wght": weight}, inplace=True)
scale_upem(source, 4000)                              # higher resolution: clean curves at any size
em = source["head"].unitsPerEm; u = em / 1000
glyphs, names = source.getGlyphSet(), source.getBestCmap()


def curve(p0, p1, p2, steps=14):
    return [tuple((1 - t) ** 2 * a + 2 * t * (1 - t) * b + t * t * c for a, b, c in zip(p0, p1, p2)) for t in (i / steps for i in range(1, steps + 1))]


def cubic(p0, p1, p2, p3, steps=40):
    return [tuple((1 - t) ** 3 * a + 3 * t * (1 - t) ** 2 * b + 3 * t * t * (1 - t) * c + t ** 3 * d for a, b, c, d in zip(p0, p1, p2, p3)) for t in (i / steps for i in range(1, steps + 1))]


def shape(name):
    pen = DecomposingRecordingPen(glyphs); glyphs[name].draw(pen)
    rings, current = [], []
    for order, pts in pen.value:
        if order == "moveTo": current = [pts[0]]
        elif order == "lineTo": current.append(pts[0])
        elif order == "qCurveTo":
            if pts[-1] is None:                       # contour without on-curve points
                pts = pts[:-1]; ini = tuple((a + b) / 2 for a, b in zip(pts[-1], pts[0])); current = [ini]; pts = (*pts, ini)
            for i, c in enumerate(pts[:-1]):
                end = pts[-1] if i == len(pts) - 2 else tuple((a + b) / 2 for a, b in zip(c, pts[i + 1]))
                current += curve(current[-1], c, end)
        elif order in ("closePath", "endPath") and len(current) > 2: rings.append(current)
    # TrueType: fill runs clockwise and holes counter-clockwise
    area = lambda r: sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(r, r[1:] + r[:1]))
    full = unary_union([Polygon(r).buffer(0) for r in rings if area(r) < 0])
    gaps = unary_union([Polygon(r).buffer(0) for r in rings if area(r) > 0])
    return full.difference(gaps)


def ene(height):
    width, pole = height * .90, height * .20
    X = lambda x: pole + (x - 144) * (width - 2 * pole) / 224
    Y = lambda y: height - y / 290 * height * .78
    p = [(X(368), height + 9), (X(206), height + 9), (X(206), Y(0))]
    p += cubic(p[-1], (X(212), Y(100)), (X(276), Y(200)), (X(326), Y(264)))
    p += cubic(p[-1], (X(346), Y(293)), (X(368), Y(283)), (X(368), Y(250)))
    drop = Polygon(p)
    return box(0, 0, width, height).difference(drop).difference(rotate(drop, 180, origin=(width / 2, height / 2))), width


def melts(g, joins=44, rim=15):
    if g.geom_type == "MultiPolygon":                               # accents and dots do not merge into the letter
        return unary_union([melts(x, joins, rim) for x in g.geoms])
    j, c = joins * u, rim * u
    full = g.buffer(j, quad_segs=24).buffer(-j, quad_segs=24).difference(g)
    # Joints are filled: small and compact. Openings and long curves stay as they are
    together = [x for x in getattr(full, "geoms", [full]) if x.area < 2600 * u * u and x.area > .010 * x.length ** 2]
    g = unary_union([g, *together]).buffer(3 * u).buffer(-3 * u)
    return g.buffer(-c, quad_segs=12).buffer(c, quad_segs=12)       # and edges are smoothed


def draws(g):
    pen = TTGlyphPen(None)
    for pol in getattr(g, "geoms", [g]):
        for ring, clockwise in [(pol.exterior, True), *((i, False) for i in pol.interiors)]:
            pts = [(round(x), round(y)) for x, y in ring.simplify(.35 * u).coords[:-1]]
            pts = [p for i, p in enumerate(pts) if p != pts[i - 1]]
            if len(pts) < 3: continue
            if ring.is_ccw == clockwise: pts.reverse()
            pen.moveTo(pts[0]); [pen.lineTo(p) for p in pts[1:]]; pen.closePath()
    return pen.glyph()


others = {}
for name in source.getGlyphOrder():
    g = shape(name)
    if not g.is_empty: others[name] = g
height = source["OS/2"].sCapHeight
side = source["hmtx"]["H"][1]
g, width = ene(height)
old, fresh, progress = others["N"], translate(g, side, 0), source["hmtx"]["N"][0]
moves = (width + 2 * side - progress) / 2
for name in ("N", "Ntilde", "Nacute", "Ncaron", "uni0145"):       # the Ñ and its siblings use the same N
    if name in others:
        sign = others[name].difference(old.buffer(2 * u))
        others[name] = unary_union([fresh, translate(sign, moves, 0)]); source["hmtx"][name] = (round(width + 2 * side), side)
for name, g in others.items():
    f = melts(g)
    source["glyf"][name] = draws(f if not f.is_empty and f.area > g.area * .6 else g)   # very thin punctuation marks, untouched
    source["glyf"][name].recalcBounds(source["glyf"])
    source["hmtx"][name] = (source["hmtx"][name][0], source["glyf"][name].xMin)
for table in ("fpgm", "prep", "cvt ", "gasp", "STAT", "DSIG"):
    if table in source: del source[table]
for r in list(source["name"].names):
    if r.nameID in (1, 3, 4, 6, 16, 17, 25) or r.nameID > 255: source["name"].removeNames(nameID=r.nameID)
for i, t in {1: "Nakar", 2: "Regular", 3: "Nakar 1.0", 4: "Nakar", 6: "Nakar-Regular"}.items(): source["name"].setName(t, i, 3, 1, 0x409)
source["OS/2"].usWeightClass = 400; source["head"].macStyle = 0; source["OS/2"].fsSelection = source["OS/2"].fsSelection & ~0x21 | 0x40
source.save(output)
print(output, len(others), "glyphs")
