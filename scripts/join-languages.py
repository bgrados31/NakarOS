#!/usr/bin/env python3
"""Merges a language file that changed on two branches: keeps strings from both, sorted.
Usage, with the git conflict open: python3 scripts/join-languages.py [languages/es.json]
Warns about entries each branch translated differently; the current branch wins there."""
import json, subprocess, sys
path = sys.argv[1] if len(sys.argv) > 1 else "languages/es.json"
reads = lambda n: json.loads(subprocess.run(["git", "show", f":{n}:{path}"], capture_output=True, text=True, check=True).stdout)
def merge(a, b, at=""):
    # one branch split it by context and the other did not: keep the contexts
    if isinstance(a, dict) and isinstance(b, str): b = {"": b}
    if isinstance(b, dict) and isinstance(a, str): a = {"": a}
    if not (isinstance(a, dict) and isinstance(b, dict)):
        if a != b: print(f"different {at!r}: {a!r} · {b!r}", file=sys.stderr)
        return a
    return {k: merge(a[k], b[k], k) if k in a and k in b else a.get(k, b.get(k)) for k in sorted({*a, *b})}
mine, its = reads(2), reads(3)
order = list(mine) == sorted(mine)
r = merge(mine, its)
if not order: r = {**{k: r[k] for k in mine}, **{k: v for k, v in r.items() if k not in mine}}
open(path, "w").write(json.dumps(r, ensure_ascii=False, indent=1) + "\n")
