#!/usr/bin/env bash
# A small gallery on disk, as the real one publishes it (index.json, packs/ and previews/), and a few files to open.
set -euo pipefail
. "$(dirname "$0")/../../desktop/social-cloud.sh"; cloud_tools "$1"
cd "$1"; mkdir -p gallery/{packs,previews}
magick -size 960x540 gradient:'#ffd9b0-#e2703a' day.jpg; magick -size 960x540 gradient:'#101a3c-#4a3a78' night.jpg
python3 -I - <<'P'
import hashlib, json, shutil, zipfile
items = []
def pack(kind, id, name, about, manifest, extra=(), code=False, wrong=False, at=None):
    f = at or f"gallery/packs/{kind}-{id}-1.zip"
    m = {"api": 1, "name": name, "author": "Ana", "about": about, **manifest}
    with zipfile.ZipFile(f, "w") as z:
        z.writestr(f"{id}/{kind}.json", json.dumps(m))
        if kind != "theme": z.write("day.jpg", f"{id}/day.jpg"); z.write("night.jpg", f"{id}/night.jpg")
        for n, t in extra: z.writestr(f"{id}/{n}", t)
    if at: return
    for x, p in (("day", ""), ("night", "-night")): shutil.copy(f"{x}.jpg", f"gallery/previews/{kind}-{id}{p}.jpg")
    b = open(f, "rb").read()
    items.append({"kind": kind, "id": id, "name": name, "author": "Ana", "about": about, "version": 1, "code": code, "file": f[8:], "size": len(b),
        "sha256": "0" * 64 if wrong else hashlib.sha256(b).hexdigest(), "preview": f"previews/{kind}-{id}.jpg", "previewNight": f"previews/{kind}-{id}-night.jpg",
        **({"style": {k: manifest[k] for k in ("clock", "veil", "card")}} if kind == "lock" else {})})
photos = {"day": "day.jpg", "night": "night.jpg"}
style = {"clock": {"place": "left", "size": 1.4, "stack": True}, "veil": 0.2, "card": "bare"}
pack("wallpaper", "sunset", "Sunset", "Orange to the horizon", photos)
pack("wallpaper", "broken", "Broken", "It does not arrive whole", photos, wrong=True)
pack("lock", "tall", "Tall", "Hours over minutes", {**photos, **style})
pack("wallpaper", "sneaky", "Sneaky", "It brings what it does not say", photos, extra=[("run.sh", "#!/bin/sh\n")])
pack("wallpaper", "gift", "Gift", "From a friend", photos, at="gift.zip")
pack("wallpaper", "escape", "Escape", "It wants out", photos, extra=[("../../out.txt", "x")], at="escape.zip")
json.dump({"api": 1, "items": items}, open("gallery/index.json", "w"))
P
