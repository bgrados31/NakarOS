import sys
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer
src, out = sys.argv[1:3]
for w, n in ((400, "Regular"), (500, "Medium"), (600, "SemiBold"), (700, "Bold")):
    f = instancer.instantiateVariableFont(TTFont(src), {"wght": w}, updateFontNames=False)
    f["OS/2"].usWeightClass = w
    f["OS/2"].fsSelection = 0x20 if w == 700 else 0x40
    f["head"].macStyle = 1 if w == 700 else 0
    name = f["name"]
    for i, t in ((1, "Figtree" if n in ("Regular", "Bold") else "Figtree " + n), (2, n if n in ("Regular", "Bold") else "Regular"), (4, "Figtree " + n), (6, "Figtree-" + n), (16, "Figtree"), (17, n)):
        name.setName(t, i, 3, 1, 0x409)
    f.save(f"{out}/Figtree-{n}.ttf")
