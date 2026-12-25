#!/usr/bin/env python3
"""What the pages of Settings ask for exists in the engine: every order, every word sent with it, and every field shown.

A button with no engine behind it looks fine and does nothing. This reads both sides and compares them."""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PAGES = sorted((ROOT / "apps/settings/nacre").glob("*.qml")) + [ROOT / "apps/settings/Backend.qml"]
SOURCES = ROOT / "rust/settings/src"
FILES = {"space": ["machine"], "startup": ["machine", "power", "system"], "diagnostic": ["machine"], "datetime": ["hour"], "language": ["hour"]}
SOUND = {"output", "input", "app", "options"}
# What belongs to the list itself and not to what the engine says
OF_LISTS = set("length map filter find some forEach indexOf slice join toLowerCase toUpperCase concat reduce sort split replace trim includes push keys every findIndex toFixed startsWith endsWith charAt toString match".split())


def engine(area):
    return "".join((SOURCES / f"{f}.rs").read_text() for f in FILES.get(area, [area]))


def uncommented(text):
    return re.sub(r"(?m)(^|\s)//.*$", r"\1", text)


def arguments(text, at):
    """The arguments of a call, cut by its commas."""
    depth, quote, word, out = 0, None, "", []
    while at < len(text):
        c = text[at]
        if quote:
            word += c
            if c == "\\":
                at += 1
                word += text[at]
            elif c == quote:
                quote = None
        elif c in "\"'`":
            quote, word = c, word + c
        elif c in ")]}" and depth == 0:
            return out + [word.strip()]
        elif c == "," and depth == 0:
            out, word = out + [word.strip()], ""
        else:
            depth += (c in "([{") - (c in ")]}")
            word += c
        at += 1
    return out


def words(payload):
    """The keys of a literal object, at any depth."""
    bare = re.sub(r'"(?:\\.|[^"\\])*"(?!\s*:)', '""', payload)
    return {m[1] or m[2] for m in re.finditer(r'[{,]\s*(?:"(\w+)"|(\w+))\s*:', bare)}


def main():
    table = (SOURCES / "lib.rs").read_text()
    orders = {(m[1], a) for m in re.finditer(r'\("(\w+)", ((?:"[\w-]*"(?: \| )?)+)\)\s*=>', table) for a in re.findall(r'"([\w-]*)"', m[2])}
    areas = {a for a, _ in orders}
    wrong, sent, read = [], 0, 0

    def order(where, area, actions, payload):
        nonlocal sent
        sent += 1
        for action in actions:
            if (area, action) not in orders:
                wrong.append(f"{where}: no order «{area} {action}»")
        for word in words(payload) if payload.lstrip().startswith("{") or "? {" in payload else ():
            if f'"{word}"' not in said[area]:
                wrong.append(f"{where}: «{area} {'/'.join(actions)}» does not know «{word}»")

    said = {a: engine(a) for a in areas if (SOURCES / f"{FILES.get(a, [a])[0]}.rs").exists()}
    everything = "".join(f.read_text() for f in (ROOT / "rust").glob("*/src/**/*.rs"))
    for page in PAGES:
        text = uncommented(page.read_text())
        line = lambda at: f"{page.name}:{text.count(chr(10), 0, at) + 1}"
        for m in re.finditer(r"\b(applyChange|call|ask|change)\(", text):
            if text[: m.start()].endswith("function "):
                continue
            a = arguments(text, m.end())
            if m[1] == "ask" and re.fullmatch(r'"\w+\.\w+"', a[0]):
                area, action = a[0].strip('"').split(".")
                order(line(m.start()), area, [action], a[1])
            elif m[1] == "change" and page.name == "PageMedia.qml":
                order(line(m.start()), "sound", [a[0].strip('"')] if a[0].startswith('"') else ["output", "input"], a[1])
            elif m[1] in ("applyChange", "call") and re.fullmatch(r'"\w+"', a[0]) and len(a) > 1:
                named = re.findall(r'"([\w-]+)"', a[1])
                if named:
                    order(line(m.start()), a[0].strip('"'), named, a[2] if len(a) > 2 else "")
        if page.name == "PageMascot.qml":
            for m in re.finditer(r"\bput\(", text):
                if not text[: m.start()].endswith("function "):
                    order(line(m.start()), "mascot", ["apply"], arguments(text, m.end())[0])

        # Which area each name of the page comes from: `net: app.be.network`, `wifi: net.wifi || ({})`
        names = {}
        for m in re.finditer(r"property \w+ (\w+): .*?\bbe\.(\w+)\b", text):
            if m[2] in said:
                names[m[1]] = m[2]
        for _ in range(2):
            for m in re.finditer(r"property \w+ (\w+): \(?(?:root\.)?(\w+)\.\w+", text):
                if m[2] in names:
                    names.setdefault(m[1], names[m[2]])
        source = None
        for n, row in enumerate(text.split("\n"), 1):
            seen = []
            if m := re.search(r"\bmodel: (.*)", row):
                found = re.findall(r"\b(?:root|page)\.(\w+)", m[1])
                source = next((names[f] for f in found if f in names), None)
                if re.search(r"=> \(\{|\.map\(|\?.*:.*\[", m[1]):
                    source = None
            elif source:
                seen += [(source, k) for k in re.findall(r"\bmodelData\.(\w+)", row)]
            for m in re.finditer(r"\b(?:root|page)\.(\w+)((?:\??\.\w+)+)", row):
                for k in re.findall(r"\w+", m[2]) if m[1] in names else ():
                    if k in OF_LISTS:
                        break
                    seen.append((names[m[1]], k))
            for area, k in seen:
                read += 1
                # The graphics card is told by «system», and the screens page shows it
                if k not in OF_LISTS and f'"{k}"' not in said[area] and not (area == "screens" and f'"{k}"' in said["system"]):
                    wrong.append(f"{page.name}:{n}: the engine never says «{k}» in «{area}»" + ("" if f'"{k}"' in everything else ", nor anywhere"))
    for w in sorted(set(wrong)):
        print("✘", w)
    print(f"{'✘' if wrong else '✔'} Settings and its engine: {sent} orders and {read} fields compared, {len(set(wrong))} wrong")
    return bool(wrong)


if __name__ == "__main__":
    sys.exit(main())
