#!/usr/bin/env python3
"""The web page. Usage: build.py OUTPUT      Leaves it ready to serve: English at the root and Spanish in es/.
page.html has the text in English between [[ ]]; es.json, what it says in Spanish. download.json, what can be downloaded.
Nako comes from the desktop: its shaders and its movements are read from components/Nakar/Nako."""
import hashlib, json, pathlib, re, shutil, sys

HERE = pathlib.Path(__file__).parent; ROOT = HERE.parent; NAKO = ROOT / "components/Nakar/Nako"
SITE, REPO = "https://nakaros.vercel.app/", "https://github.com/bgrados31/NakarOS"
get = json.loads((HERE / "download.json").read_text())

# ── what repeats ──
APPS = [
    ("files", "Files", "Your folders with their photos in sight", "Look inside a file without opening it, sort in columns, and undo what you moved by mistake."),
    ("gallery", "Gallery", "Your photos by date", "Albums, favorites, videos, and an editor to crop, straighten, and give light."),
    ("music", "Music", "Your songs, radio, and podcasts", "With covers and lyrics that follow the song."),
    ("player", "Player", "For everything that plays", "Video and music with a queue, subtitles, and picture adjustments."),
    ("documents", "Documents", "Read, sign, and organize PDFs", "Underline, write in the margin, and move pages around."),
    ("settings", "Settings", "The whole computer in one place", "In plain words, with a search box that understands you."),
]
ASK = [("clock", "Remind me in 20 minutes to water the plants"), ("rain", "Is it going to rain?"), ("study", "Let’s study for 25 minutes"), ("key", "Where did I leave the storage key?"), ("letter", "Write to Ana in a bottle"), ("music", "Put on some music")]
STEPS = [("Download it", "{first}"),
    ("Put it on a USB stick", "In Windows, use <a href=\"https://rufus.ie\">Rufus</a>: choose your USB stick and the file, press Start, and if it asks, pick “DD Image”. In Linux or Mac, <a href=\"https://etcher.balena.io\">balenaEtcher</a>. The USB stick is erased."),
    ("Start from the USB stick", "Restart pressing F12, F9, or Esc, and choose it. If the computer refuses, turn off <a href=\"{repo}/blob/main/docs/installer.md#starting-the-disc\">Secure Boot</a>."),
    ("Try it, and install it if you like it", "It opens without touching your disk. The installer asks a few questions and takes about ten minutes.")]
QUESTIONS = [
    ("Does it erase Windows?", "Only if you ask it to. You can install it next to Windows, in its place, or on the whole disk. The installer tells you what will happen before it writes anything."),
    ("Do my programs work?", "Many have a version for Linux, and the Store suggests one when yours has none. Windows programs do not run directly. Many Windows games do, through Steam."),
    ("Is it ready for every day?", "It is the first public version. It has passed its tests on virtual computers, and we need to see it on many real ones. Start with a computer you can spare, or try it from the USB stick."),
    ("Why do I have to turn off Secure Boot?", "Because that check only accepts systems signed by Microsoft, and NakarOS is not signed yet. Windows works the same with it off, though a few games with anti-cheat ask for it. If Windows encrypts its disk with BitLocker, have its recovery key at hand first: it will ask for it once."),
    ("Does my graphics card work?", "Intel and AMD work from the start. For NVIDIA, the installer offers the maker’s own driver, and needs the internet to download it."),
    ("What does it cost?", "Nothing. It is free software: use it, study it, change it, and share it."),
]
# Measured on the Intel card: docs/performance-desktop.md
RACE = [("Control Center", 31), ("All your windows at once", 49), ("Start", 70)]
MEMORY, DISK = 158 * 1.048576, 8.3      # what `tests/installer/run.sh OUTPUT tight` finds used on the disk
PAINTS = [("#ff6b4a", "Coral"), ("#1f8fb8", "Sea"), ("#7a5cff", "Violet"), ("#2f9e6b", "Seaweed"), ("#e0568f", "Pink")]
TIDE = '<div class="tide" aria-hidden="true"><svg viewBox="0 0 2880 64" preserveAspectRatio="none"><path d="M0 34C240 4 480 4 720 34S1200 64 1440 34 1920 4 2160 34 2640 64 2880 34V0H0Z"/></svg></div>'
# What Nako says while you read, and what it answers
LINES = {
    "hello": "Hi! I’m Nako. Poke me, I don’t bite.", "tickle": ["Hey!", "That tickles!", "Easy, that’s my good side", "Again? All right"], "dizzy": "Stop, stop… everything is spinning",
    "night": "Shh… good night", "sun": "So much sun!", "down": "Wheee!",
    "apps": "Pick one from the dock. My favorite is Music.", "themes": "Pick a color and look at me.", "why": "Go on, start it. Nothing breaks here.", "fast": "When you play in full screen, I hold still.", "saved": "Good as new!", "painted": "This one suits me!", "windows": "Your Windows stays where it is. I only ask it for some room.",
    "download": "All you need is a USB stick.", "questions": "Any doubts? Poke me and ask.", "got": "It’s on its way! Meanwhile, look for a USB stick.", "copied": "Copied!",
    "what": "What would you like to know?", "home": "I’m off home. See you on the desktop!", "close": "Close", "leave": "Send Nako home", "back": "Call Nako", "poke": "Talk to Nako", "copy": "Copy",
    "boot": {"menu": "Pick yesterday’s, and see what happens.", "today": "Only a black screen. Restart it and pick yesterday’s.", "yesterday": "Everything is as it was. Your files never moved."},
    "ask": [["Will it erase Windows?", "Only if you ask me to. I can live next to it.", "#windows"], ["How do I install it?", "Download, USB stick, restart. The steps are here.", "#download"], ["Is it safe to try?", "From the USB stick I don’t touch your disk at all.", "#download"], ["Do a somersault", "", ""]],
    "clock": "Done! I’ll tell you in 20 minutes: water the plants.", "rain": "Yes, around five. Take the umbrella!", "study": "I’ll read by your side. Notifications can wait 25 minutes.", "key": "You told me: in the blue drawer.", "letter": "Into the water it goes. Ana will find it on her beach.", "music": "Here goes one I love!",
}

# ── Nako, from the desktop ──
def nako():
    source = (NAKO / "Nako.qml").read_text(); page = (HERE / "nako.js").read_text()
    def shader(m):
        s = (NAKO / "shaders" / m[1]).read_text().replace("#version 440", "#version 300 es\nprecision highp float; precision highp int;")
        s = re.sub(r"layout\(location = 0\) (in|out)", r"\1", s)
        s = re.sub(r"layout\(std140, binding = 0\) uniform buf \{(.*?)\n\};", lambda b: "\n".join("uniform " + l for l in re.findall(r"^\s*(\w+ \w+;)", b[1], re.M) if "qt_Matrix" not in l), s, flags=re.S)
        return "\n".join(l for l in (re.sub(r"\s*//.*", "", l).strip() for l in s.splitlines()) if l)
    def taken(m):
        name = m[1]
        if name == "symbols": return re.search(r"var kinds: \((\{.*?\})\)", (NAKO / "Symbol.qml").read_text(), re.S)[1]
        found = re.search(rf"readonly property var {name}: \((\{{.*?\}})\)\n", source, re.S) or re.search(rf"^    function {name}\((?:.*\}}|.*\{{\n(?:.*\n)*?    \}})\n", source, re.M)
        assert found, f"{name} is no longer in Nako.qml"
        return found[1] if found.re.groups else re.sub(r"\s+// .*", "", found[0]).strip()
    page = re.sub(r"/\*\{(\w+\.frag)\}\*/", shader, page)
    page = re.sub(r"/\*\{(\w+)\}\*/", taken, page)
    return page.replace("qt_TexCoord0", "uv").replace("qt_Opacity", "alpha")

def build(out):
    if out.exists(): shutil.rmtree(out)
    shutil.copytree(HERE / "img", out / "img"); shutil.copytree(HERE / "fonts", out / "fonts")
    files = {"style.css": (HERE / "style.css").read_text(), "page.js": nako() + (HERE / "page.js").read_text()}
    for n, t in files.items(): (out / n).write_text(t)
    shutil.copy(HERE / "vercel.json", out)
    stamp = hashlib.sha256("".join(files.values()).encode()).hexdigest()[:8]
    spanish = json.loads((HERE / "es.json").read_text()); used, missing = set(), []
    for lang in ("en", "es"):
        def say(t):
            if lang == "en": return t
            used.add(t)
            if t not in spanish: missing.append(t); return t
            return spanish[t]
        def all(v): return say(v) if isinstance(v, str) and v and v[0] != "#" else [all(x) for x in v] if isinstance(v, list) else {k: all(x) for k, x in v.items()} if isinstance(v, dict) else v
        size = lambda b: f"{b / 1e9:.1f} GB".replace(".", "." if lang == "en" else ",")
        parts = get["files"]; iso = get["name"]; one = len(parts) == 1
        if not parts: files = '<p class="note">[[The file is being uploaded. Come back in a while.]]</p>'
        elif one: files = f'<p class="files"><a class="button main" data-get href="{parts[0]["url"]}">[[Download]]<small>{size(get["size"])}</small></a></p>' + \
            (f'<p class="note">[[The download starts on SourceForge. If it is slow for you, it is also]] <a href="{get["mirror"]}">[[on GitHub, in parts]]</a>.</p>' if get.get("mirror") else "")
        else:
            names = [p["url"].rsplit("/", 1)[1] for p in parts]
            files = '<p class="files">' + "".join(f'<a class="button main" data-get href="{p["url"]}">[[Part]] {i}<small>{size(p["size"])}</small></a>' for i, p in enumerate(parts, 1)) + "</p>" + \
                f'<p class="note">[[It comes in parts because GitHub does not accept files this big. Download them all into the same folder. To join them in Windows, open Terminal in that folder and write:]]</p><pre><code>cmd /c copy /b {"+".join(names)} {iso}</code></pre><p class="note">[[In Linux or Mac:]]</p><pre><code>cat {" ".join(names)} &gt; {iso}</code></pre>'
        first = "[[It is a single file.]]" if one else "[[Get all the parts and join them.]]"
        put = {
            "lang": lang, "root": "" if lang == "en" else "../", "path": "" if lang == "en" else "es/", "home": "./", "other": "es/" if lang == "en" else "../", "otherlang": "es" if lang == "en" else "en", "site": SITE, "stamp": stamp,
            "version": get["version"], "iso": iso, "sha256": get["sha256"], "files": files,
            "dock": "".join(f'<button type="button" role="tab" id="tab-{i}" aria-controls="app-{i}" aria-selected="{"true" if not k else "false"}"><img src="{{root}}img/{i}.svg" width="48" height="48" alt="">[[{n}]]</button>' for k, (i, n, *_ ) in enumerate(APPS)),
            "shots": "".join(f'<div class="shot" role="tabpanel" id="app-{i}" aria-labelledby="tab-{i}"><img class="window" src="{{root}}img/{lang}/{i}.webp" width="1180" height="770" loading="lazy" alt="[[{n}]]"><div><h3>[[{t}]]</h3><p>[[{d}]]</p></div></div>' for i, n, t, d in APPS),
            "asks": "".join(f'<li><button type="button" data-ask="{i}">[[{t}]]</button></li>' for i, t in ASK),
            "steps": "".join(f"<li><h3>[[{t}]]</h3><p>{d if d.startswith('{') else f'[[{d}]]'}</p></li>" for t, d in STEPS).replace("{first}", first),
            "answers": "".join(f"<details><summary>[[{q}]]</summary><p>[[{a}]]</p></details>" for q, a in QUESTIONS),
            "tide": TIDE, "bars": "".join(f'<i style="--h:{h}%"></i>' for h in (22, 46, 78, 38, 92, 60, 100, 52, 84, 34, 66, 26)),
            "bubbles": "".join(f'<i style="--x:{x}%;--s:{s}px;--t:{t}s;--d:-{d}s"></i>' for x, s, t, d in ((4, 14, 19, 3), (13, 8, 14, 9), (31, 10, 17, 1), (52, 18, 23, 12), (63, 8, 15, 6), (78, 12, 18, 15), (90, 20, 25, 8), (97, 9, 16, 2))),
            "race": "".join(f'<div style="--ms:{ms}"><dt>[[{n}]]</dt><dd><u><i></i></u><b><span>{ms}</span> ms</b></dd></div>' for n, ms in RACE),
            "paints": "".join(f'<button type="button" data-paint="{c}" aria-pressed="{"true" if not k else "false"}" style="--c:{c}" aria-label="[[{n}]]" title="[[{n}]]"></button>' for k, (c, n) in enumerate(PAINTS)),
            "memory": str(round(MEMORY)), "disk": f"{DISK:.1f}".replace(".", "." if lang == "en" else ","),
            "lines": json.dumps({k: all(v) for k, v in LINES.items()}, ensure_ascii=False).replace("<", "\\u003c"), "repo": REPO,
        }
        page = (HERE / "page.html").read_text()
        page = re.sub(r"\{(dock|shots|asks|steps|answers|files|tide|bars|bubbles|race|paints)\}", lambda m: put[m[1]], page)
        page = re.sub(r"\[\[(.+?)\]\]", lambda m: say(m[1]), page)
        page = re.sub(r"\{(\w+)\}", lambda m: put.get(m[1], m[0]), page)
        folder = out / put["path"]; folder.mkdir(exist_ok=True); (folder / "index.html").write_text(page)
    if missing: sys.exit("Missing in es.json:\n" + json.dumps(dict.fromkeys(missing, ""), ensure_ascii=False, indent=1))
    sometimes = {"Download", "It is a single file.", "The file is being uploaded. Come back in a while.", "Part", "In Linux or Mac:", "Get all the parts and join them.", "The download starts on SourceForge. If it is slow for you, it is also", "on GitHub, in parts",
        "It comes in parts because GitHub does not accept files this big. Download them all into the same folder. To join them in Windows, open Terminal in that folder and write:"}      # what it says depends on download.json
    if old := set(spanish) - used - sometimes: print("No longer used in es.json:", *sorted(old), sep="\n  ")

build(pathlib.Path(sys.argv[1]))
