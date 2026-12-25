#!/usr/bin/env python3
"""Generates `rust/desktop/data/emojis.tsv` from Unicode `emoji-test.txt` and CLDR (`es` + `en`).
Run manually when updating Unicode/CLDR; the `nakar` binary embeds the result and uses no network."""
import os
import re
import unicodedata
import urllib.request
import xml.etree.ElementTree as ET

BASE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(BASE, "emojis.tsv")

URLS = {
    "test": "https://unicode.org/Public/emoji/latest/emoji-test.txt",
    "es": "https://raw.githubusercontent.com/unicode-org/cldr/main/common/annotations/es.xml",
    "en": "https://raw.githubusercontent.com/unicode-org/cldr/main/common/annotations/en.xml",
}

GROUP_MAP = {
    "Smileys & Emotion": "faces",
    "People & Body": "gestures",
    "Animals & Nature": "nature",
    "Food & Drink": "food",
    "Travel & Places": "travel",
    "Activities": "activities",
    "Objects": "objects",
    "Symbols": "symbols",
    "Flags": "flags",
}

# The font of the system (Noto Color Emoji) draws up to this version of Unicode: a newer one would be an empty box
NEWEST = 17.0

SKIN_TONES = {"1F3FB", "1F3FC", "1F3FD", "1F3FE", "1F3FF"}


def fetch(url):
    req = urllib.request.Request(url, headers={"User-Agent": "nakar"})
    with urllib.request.urlopen(req, timeout=30) as r:
        return r.read().decode("utf-8")


def fold(s):
    s = unicodedata.normalize("NFD", s.lower())
    s = "".join(c for c in s if unicodedata.category(c) != "Mn")
    return re.sub(r"\s+", " ", s).strip()


def parse_cldr(xml_text):
    tts = {}
    kw = {}
    root = ET.fromstring(xml_text)
    for ann in root.findall(".//annotation"):
        cp = ann.attrib.get("cp", "")
        if not cp or not ann.text:
            continue
        key = cp.replace("\ufe0f", "")
        if ann.attrib.get("type") == "tts":
            tts[key] = ann.text.strip()
        else:
            kw[key] = [x.strip() for x in ann.text.split("|") if x.strip()]
    return tts, kw


def main():
    test_txt = fetch(URLS["test"])
    es_tts, es_kw = parse_cldr(fetch(URLS["es"]))
    en_tts, en_kw = parse_cldr(fetch(URLS["en"]))

    group = ""
    entries = []
    seen = set()
    tone_bases = set()

    # First pass: detect bases that support Fitzpatrick skin tones
    for line in test_txt.splitlines():
        if ";" not in line or line.startswith("#"):
            continue
        left, rest = line.split(";", 1)
        if not rest.strip().startswith("fully-qualified"):
            continue
        cps = left.strip().split()
        if any(c in SKIN_TONES for c in cps):
            # Only mark single-tone bases (no multi-person ZWJ)
            if "200D" not in cps and len([c for c in cps if c in SKIN_TONES]) == 1:
                base_cps = [c for c in cps if c not in SKIN_TONES and c != "FE0F"]
                tone_bases.add("".join(chr(int(c, 16)) for c in base_cps))

    # Second pass: collect all fully-qualified base emojis
    for line in test_txt.splitlines():
        if line.startswith("# group:"):
            group = line.split(":", 1)[1].strip()
            continue
        if ";" not in line or line.startswith("#"):
            continue
        left, rest = line.split(";", 1)
        if not rest.strip().startswith("fully-qualified"):
            continue
        cps = left.strip().split()
        if any(c in SKIN_TONES for c in cps):
            continue
        cat = GROUP_MAP.get(group)
        version = re.search(r"\bE(\d+\.\d+)\s", rest)
        if not cat or (version and float(version.group(1)) > NEWEST):
            continue
        ch = "".join(chr(int(c, 16)) for c in cps)
        key = ch.replace("\ufe0f", "")
        if key in seen:
            continue
        seen.add(key)

        name_es = es_tts.get(key) or en_tts.get(key)
        if not name_es:
            # Fallback to emoji-test.txt comment
            m = re.search(r"E\d+\.\d+\s+(.+)$", rest)
            name_es = m.group(1).strip() if m else ch
        name_es = name_es[0].upper() + name_es[1:] if name_es else ch

        tokens = []
        for src in [name_es, en_tts.get(key, "")] + es_kw.get(key, []) + en_kw.get(key, []):
            for tok in fold(src).split():
                if tok and tok not in tokens:
                    tokens.append(tok)
        keys = " ".join(tokens).replace("\t", " ").replace("\n", " ")
        name_clean = name_es.replace("\t", " ").replace("\n", " ")
        has_tone = "1" if key in tone_bases else "0"
        entries.append(f"{ch}\t{cat}\t{has_tone}\t{name_clean}\t{keys}")

    with open(OUT, "w", encoding="utf-8") as f:
        f.write("\n".join(entries) + "\n")
    print(f"Generated {len(entries)} emojis in {OUT} ({os.path.getsize(OUT)} bytes)")


if __name__ == "__main__":
    main()
