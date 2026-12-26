#!/usr/bin/env bash
# The web page (site/). Usage: site.sh OUTPUT [--publish]      Without --publish it only leaves it in OUTPUT, to look at it.
# It is published on Vercel, in the nakaros project, with the account of `vercel login`. It is made with Astro: site/src.
set -euo pipefail
cd "$(dirname "$0")/.."; out=${1:?Usage: site.sh OUTPUT [--publish]}
command -v npm >/dev/null || { echo "✘ Node.js is needed" >&2; exit 1; }
export ASTRO_TELEMETRY_DISABLED=1
[[ site/node_modules/.package-lock.json -nt site/package-lock.json ]] || npm ci --prefix site --no-audit --no-fund
(cd site && npx astro build)
[[ ! -e $out || -e $out/index.html || -z $(ls -A "$out") ]] || { echo "✘ $out holds something else" >&2; exit 1; }
rm -rf "$out"; mkdir -p "$out"; cp -r site/dist/. site/vercel.json "$out"
[[ ${2:-} = --publish ]] || exit 0
[[ -z $(git status --porcelain site) ]] || { echo "✘ There are uncommitted changes in site/" >&2; exit 1; }
vercel() { if command -v vercel >/dev/null; then command vercel "$@"; else npx --yes vercel@latest "$@"; fi; }
vercel link --yes --project nakaros --cwd "$out"
vercel deploy --prod --yes --cwd "$out"
