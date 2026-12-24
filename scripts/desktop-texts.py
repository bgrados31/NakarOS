#!/usr/bin/env python3
"""Adds each .desktop's name, description, and search keywords in all languages from languages/*.json.

Usage: desktop-texts.py LANGUAGES_FOLDER FILE.desktop…     Modifies them in place: used when packaging, not in the repo.
A word that translates differently on screen carries the note "desktop": {"Home": {"": "Home", "desktop": "Start"}}.
"""
import json, re, sys
from pathlib import Path

LINE = re.compile(r"^(Name|GenericName|Comment|Keywords)=(.+)$")


def texts(file):
    return [m[2] for m in map(LINE.match, file.read_text().split("\n")) if m]


def put(file, languages):
    outside = []
    for l in file.read_text().split("\n"):
        outside.append(l)
        if not (m := LINE.match(l)): continue
        for code, table in languages:
            said = table.get(m[2])
            if isinstance(said, dict): said = said.get("desktop") or said.get("")
            if said and said != m[2]: outside.append(f"{m[1]}[{code}]={said}")
    file.write_text("\n".join(outside))


if __name__ == "__main__":
    languages = [(i.stem.replace("-", "_"), json.loads(i.read_text())) for i in sorted(Path(sys.argv[1]).glob("*.json"))]
    for a in sys.argv[2:]: put(Path(a), languages)
