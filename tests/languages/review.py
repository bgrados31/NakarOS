"""User-visible texts: ensure all go through qsTr / t / tr! and every language has them all (docs/languages.md).

review.py                 checks everything; fails if anything is missing
review.py sueltos PATH…   unwrapped texts in those folders or files, with line numbers
review.py faltan EN       texts missing from languages/EN.json, as JSON to fill in
"""
import json, re, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCREENS = ["apps", "components", "base", "themes/tide", "login", "lock"]
STRING = r'(?:"(?:[^"\\\n]|\\.)*"|\'(?:[^\'\\\n]|\\.)*\'|`(?:[^`\\]|\\.)*`)'
WORD = re.compile(r"[A-Za-zÁÉÍÓÚÑáéíóúñü]{2,}")
# what is visible: two words, one with an accent or Spanish mark, or a single capitalized word
VISIBLE = re.compile(r"[a-záéíóúñü,:]\s+[«¿¡(]?[a-záéíóúñüA-Z]|[áéíóúñ¿¡«»…]|^[A-ZÁÉÍÓÚÑ][a-záéíóúñü]+$")
CODE = re.compile(r"^(M|m)[\d. -]|[{};]|://|^[./~$]|^\s*(import|function|return|sh|if|for)\b|=\"|^[a-z-]+: |^[A-Z][\w-]*/[\w-]+|\.(qml|js|json|png|jpg|svg|desktop)$")
APART = re.compile(r"(\bkeys: ?|sequence: ?|sequences: ?\[[^\]]*|console\.\w+\(|font\.family:|family:|objectName:|target:|property string (kind|id)|\.test\(|throw new Error\(|setProperty\(|Quickshell\.env\(|execDetached\(\[?|command: ?\[|import |icon: ?|name: ?|iconName: ?|===? ?|!==? ?|case |includes\(|startsWith\(|endsWith\(|indexOf\(|split\(|act: ?|id: ?|slot: ?|\bPathSvg \{ path: ?)$")


def without_comments(t):
    """Comments blanked out (same lines and columns), without touching comment-like text inside a string."""
    return re.sub(rf"({STRING}|(?<=[(=,:&|!?{{ ])/(?![/*])(?:[^/\\\n]|\\.)+/(?=[.,;)gimsu ]))|//[^\n]*|/\*.*?\*/", lambda m: m[1] or re.sub(r"[^\n]", " ", m[0]), t, flags=re.S)


def without_comments_rs(t):
    return re.sub(r'("(?:[^"\\]|\\.)*"|\'(?:[^\'\\\n]|\\.)\')|//[^\n]*|/\*.*?\*/', lambda m: m[1] or re.sub(r"[^\n]", " ", m[0]), t, flags=re.S)


def value(lit):
    return re.sub(r"\\(u\{?([0-9a-fA-F]+)\}?|\n\s*|.)", lambda m: chr(int(m[2], 16)) if m[2] else "" if m[1][0] == "\n" else {"n": "\n", "t": "\t", "r": "\r"}.get(m[1], m[1]), lit[1:-1], flags=re.S)


def files(at, *kinds):
    for d in at:
        r = Path(d) if Path(d).is_absolute() else ROOT / d
        yield from ([r] if r.is_file() else sorted(p for x in kinds for p in r.rglob(f"*.{x}") if "target" not in p.parts))


def aside(t):
    """Lines with "// untranslated", the one after it when it stands alone, or from "// untranslated: from here" to "// untranslated: to here"."""
    outside, inside = set(), False
    for n, l in enumerate(t.split("\n")):
        if "untranslated: from here" in l: inside = True
        if inside or "// untranslated" in l: outside.add(n)
        if l.strip() == "// untranslated": outside.add(n + 1)
        if "untranslated: to here" in l: inside = False
    return outside


def used():
    """{text: {notes}} for everything going through qsTr, t, or tr!"""
    all = {}
    for f in files(SCREENS, "qml", "js"):
        for m in re.finditer(rf"\bqsTr\(\s*({STRING})\s*(?:,\s*({STRING}))?", without_comments(f.read_text())):
            all.setdefault(value(m[1]), set()).add(value(m[2]) if m[2] else "")
    all["1.5"] = {""}      # the decimal mark: nakar_language::coma
    for f in files(["rust"], "rs"):
        if f.parts[-3] == "language": continue
        for m in re.finditer(r'(?:(?<![\w.])t\(|\btr!\()\s*("(?:[^"\\]|\\.)*")', f.read_text()):
            all.setdefault(value(m[1]), set()).add("")
    # The windows in Rune hand their texts to helpers (`p.note("Profile", …)`): every visible string there is one to translate
    for _, _, v in rune():
        if v not in all: all[v] = {""}
    # The NakarOS widget cards: nakar_language::of_data
    for f in files(["base/widgets"], "json"):
        d = json.loads(f.read_text())
        for x in [d.get("name"), d.get("description")] + [y for o in d.get("options", []) for y in [o.get("label")] + [c.get("label") for c in o.get("choices", [])]]:
            if x: all.setdefault(x, set()).add("")
    # The names of the factory themes and their wallpapers: the same function
    for f in files(["themes"], "json"):
        if f.name != "theme.json": continue
        d = json.loads(f.read_text())
        for x in [d.get("name")] + [w.get("name") for w in d.get("wallpapers", [])]:
            if x: all.setdefault(x, set()).add("")
    # The lock screens that come with NakarOS: the same function
    for f in files(["lock/styles"], "json"):
        d = json.loads(f.read_text())
        for x in (d["name"], d["about"]): all.setdefault(x, set()).add("")
    # The launcher names, written into each .desktop by scripts/desktop-texts.py
    for f in files(["apps", "base", "installer"], "desktop"):
        for m in re.finditer(r"^(?:Name|GenericName|Comment|Keywords)=(.+)$", f.read_text(), re.M): all.setdefault(m[1], set()).add("")
    # The boot menu and the disk password
    for f in ("nix/boot.nix", "nix/brand.nix", "nix/finger.nix"):
        for m in re.finditer(r'\bt "([^"]+)"', (ROOT / f).read_text()): all.setdefault(m[1], set()).add("")
    return all


def rune():
    """Every visible string of the Rune windows, except the lines with "// untranslated" and the tests."""
    for f in files(["rune"], "rs"):
        raw = f.read_text(); outside = aside(raw)
        t = re.split(r"\n#\[(?:cfg\(test\)|test)\]", without_comments_rs(raw))[0]
        for m in re.finditer(r"""'(?:[^'\\\n]|\\.)'|"(?:[^"\\]|\\.)*\"""", t, re.S):
            if m[0][0] != '"': continue
            v, before, n = value(m[0]), t[max(0, m.start() - 40):m.start()], t.count("\n", 0, m.start())
            if n in outside or CODE.search(v) or re.search(r"(eprintln!|println!|panic!|expect|concat!|format!)\(\s*$", before): continue
            if re.search(r"\b(say|said|fill)\(\s*$", before) or VISIBLE.search(v) and re.match(r"[A-Z“%¿¡]", v): yield f, n + 1, v


def loose(at):
    for f in files(at, "qml", "js"):
        raw = f.read_text(); clean = without_comments(raw); outside = aside(raw)
        for m in re.finditer(STRING, clean):
            v, before = value(m[0]), clean[max(0, m.start() - 160):m.start()]
            n = clean.count("\n", 0, m.start())
            if not WORD.search(v) or not VISIBLE.search(v) or CODE.search(v): continue
            if re.search(rf"qsTr\(\s*(?:{STRING}\s*,\s*)?$", before) or APART.search(before) or n in outside: continue
            yield f, n + 1, v
    for f in files(at, "rs"):
        raw = f.read_text(); outside = aside(raw)
        t = re.split(r"\n#\[(?:cfg\(test\)|test)\]", without_comments_rs(raw))[0]
        for m in re.finditer(r"""'(?:[^'\\\n]|\\.)'|r#*"|"(?:[^"\\]|\\.)*\"""", t, re.S):
            if m[0][0] != '"': continue
            v, before, n = value(m[0]), t[max(0, m.start() - 60):m.start()], t.count("\n", 0, m.start())
            if len(WORD.findall(v)) < 2 and not re.search("[áéíóúñ¿¡«…]", v): continue
            if not VISIBLE.search(v) or CODE.search(re.sub(r"\{\w*(:[^{}]*)?\}", "0", v)) or v.startswith(("Usage: ", "usage: ")): continue
            if re.search(r"((?<![\w.])t|\btr!|eprintln!|panic!|expect|unreachable!|concat!|cfg|println!)\(\s*$", before) or n in outside: continue
            yield f, n + 1, v


def gaps(s):
    return sorted(re.findall(r"%\d|%n|\{\w*\}", s))


def main():
    order, *rest = sys.argv[1:] or ["all"]
    if order == "loose":
        n = 0
        for n, (f, line, v) in enumerate(loose(rest), 1): print(f"{f.relative_to(ROOT)}:{line}: {v!r}")
        print(f"{n} unwrapped"); return n > 0
    in_use = used()
    if order == "lacking":
        has = json.loads((ROOT / f"languages/{rest[0]}.json").read_text())
        print(json.dumps({k: "" if n == {""} else {x: "" for x in sorted(n)} for k, n in sorted(in_use.items()) if k not in has}, ensure_ascii=False, indent=1)); return 0
    bad = 0
    pending = [l.split("#")[0].strip() for l in (ROOT / "tests/languages/pending.txt").read_text().splitlines()]
    pending = [ROOT / l for l in pending if l]
    for f, line, v in loose(SCREENS + ["rust"]):
        if any(p == f or p in f.parents for p in pending): continue
        print(f"✘ unwrapped: {f.relative_to(ROOT)}:{line}: {v!r}"); bad += 1
    for i in sorted((ROOT / "languages").glob("*.json")):
        said = json.loads(i.read_text()); its = 0
        for k, notes in in_use.items():
            d = said.get(k); d = d if isinstance(d, dict) else {"": d}
            for n in notes:
                x = d.get(n) or d.get("")
                if not x: print(f"✘ {i.name}: falta {k!r}" + (f" ({n})" if n else ""))
                elif gaps(x) != gaps(k): print(f"✘ {i.name}: does not carry the same data {k!r} → {x!r}")
                else: continue
                its += 1
        for k in said.keys() - in_use.keys(): print(f"✘ {i.name}: sobra {k!r}"); its += 1
        print(f"{'✘' if its else '✔'} {i.name}: {len(said)} textos"); bad += its
    print(f"{'✘' if bad else '✔'} {len(in_use)} texts in the code, {bad} to fix, {len(pending)} folders pending")
    return bad > 0


sys.exit(main())
