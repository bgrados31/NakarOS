#!/usr/bin/env bash
# The web page (site/). Usage: site.sh OUTPUT [--publish]      Without --publish it only leaves it in OUTPUT, to look at it.
# It is published on Vercel, in the nakaros project, with the account of `vercel login`. Its address is SITE, in site/build.py.
set -euo pipefail
cd "$(dirname "$0")/.."; out=${1:?Usage: site.sh OUTPUT [--publish]}
command -v python3 >/dev/null || { echo "✘ python3 is needed" >&2; exit 1; }
python3 site/build.py "$out"
[[ ${2:-} = --publish ]] || exit 0
[[ -z $(git status --porcelain site) ]] || { echo "✘ There are uncommitted changes in site/" >&2; exit 1; }
vercel() { if command -v vercel >/dev/null; then command vercel "$@"; else npx --yes vercel@latest "$@"; fi; }
vercel link --yes --project nakaros --cwd "$out"
vercel deploy --prod --yes --cwd "$out"
