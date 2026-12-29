#!/usr/bin/env bash
# A version of NakarOS, ready for computers to update to it: what it says about itself, its sources and its programs already
# made. Usage: release.sh FOLDER [--publish]. The number comes from VERSION and what changes from releases/NUMBER.json.
# Without --publish it only leaves the files in FOLDER, which is enough to try them (docs/updates.md).
set -euo pipefail
cd "$(dirname "$0")/.."
for p in jq zstd curl gzip gh; do command -v "$p" >/dev/null || { echo "✘ $p is needed" >&2; exit 1; }; done
out=${1:?Usage: release.sh FOLDER [--publish]}; publish=${2:-}
fails() { echo "✘ $1" >&2; exit 1; }
# The remote that is on GitHub, whatever it is called: `github` before any other
remote=$( { git remote | grep -x github; git remote; } | while read -r r; do case $(git remote get-url "$r") in *github.com[:/]*) echo "$r"; break ;; esac; done) || true
repo=$([[ -z $remote ]] || git remote get-url "$remote" | sed 's#^.*github\.com.##; s#\.git$##')
version=$(<VERSION); notes=releases/$version.json

# ── what it says ──
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fails "VERSION is not a number like 0.2.0"
[[ -f $notes ]] || fails "Nobody has written what changes: $notes"
for f in releases/*.json; do
    jq -e --arg v "$(basename "$f" .json)" '.version == $v and (.date | test("^\\d{4}-\\d\\d-\\d\\d$")) and (.important | type == "boolean")
        and (.text | has("en")) and all(.text[]; (.summary | length > 0) and all(.new, .better, .fixed, .attention; . == null or type == "array"))
        and (.important == false or all(.text[]; .attention | length > 0))' "$f" >/dev/null || fails "$f is not complete"
    # The other languages read the English one when theirs is missing (`told` in rust/settings, `words` in base/Versions.qml)
    jq -e '.text | has("es")' "$f" >/dev/null || fails "$f is missing es"
done
[[ $(ls releases | sed 's/\.json$//' | sort -V | tail -1) = "$version" ]] || fails "There are notes for a version newer than $version"
if [[ $publish = --publish ]]; then
    [[ -n $repo ]] || fails "No remote of this repository is on GitHub"
    [[ -z $(git status --porcelain) ]] || fails "There are uncommitted changes"
    git -c credential.helper= -c credential.helper='!gh auth git-credential' fetch --quiet "$remote"
    [[ $(git rev-parse HEAD) = "$(git rev-parse "$remote/main")" ]] || fails "What is published has to be what is on main"
    ! gh release view "v$version" --repo "$repo" >/dev/null 2>&1 || fails "v$version is already published"
fi
mkdir -p "$out"; out=$(realpath "$out"); [[ -z $(ls -A "$out") ]] || fails "$out is not empty"

# ── its sources: the same ones the installer leaves on the computer ──
sources=$(nix eval --raw '.#nixosConfigurations.standard.config.environment.etc."nakar/sources".source')
tar --sort=name --mtime=@1 --owner=0 --group=0 --numeric-owner -C "$sources" -cf - . | gzip -9n >"$out/sources.tar.gz"

# ── its programs, already made: only what the official store does not have ──
nix build .#pieces --no-link
work=$(mktemp -d); trap 'chmod -R u+w "$work"; rm -rf -- "$work"' EXIT; mkdir -p "$work/made/nar"
printf 'StoreDir: /nix/store\nWantMassQuery: 1\nPriority: 10\n' >"$work/made/nix-cache-info"
nix path-info --recursive --json --json-format 1 "$(nix eval --raw .#pieces)" 2>/dev/null >"$work/all" || nix path-info --recursive --json "$(nix eval --raw .#pieces)" >"$work/all"
jq -r 'keys[]' "$work/all" | sed 's#^/nix/store/\([^-]*\)-.*#url = "https://cache.nixos.org/\1.narinfo"#' >"$work/ask"
curl --silent --parallel --parallel-max 50 --head --retry 3 --config "$work/ask" --output /dev/null --write-out '%{http_code} %{url}\n' | sed 's#https://cache.nixos.org/##; s#\.narinfo$##' | grep -E '^[0-9]{3} ' >"$work/said" || true
[[ $(grep -cE '^(200|404) ' "$work/said") = $(wc -l <"$work/ask") ]] || fails "The official store does not answer for everything"
# The boot image and the trimmed firmware are left out: each computer makes its own, the second one from an official piece
jq -r --rawfile said "$work/said" '($said | [scan("404 (\\w+)")[0]] | map({(.): true}) | add) as $absent | to_entries[]
    | select($absent[.key | sub("^/nix/store/"; "") | split("-")[0]] and (.key | test("-initrd-|-nakaros-firmware-") | not)) | [.key, .value.narHash, .value.narSize, ([.value.references[] | sub("^/nix/store/"; "")] | join(" ")), (.value.ca // "")] | @tsv' "$work/all" >"$work/own"
piece() {
    IFS=$'\t' read -r path hash size references ca <<<"$1"
    local name=${path#/nix/store/}; local id=${name%%-*} file sum
    file=$2/nar/$id.nar.zst
    nix-store --dump "$path" | zstd -q -10 -o "$file"
    sum=$(sha256sum "$file" | cut -d' ' -f1)
    { printf 'StorePath: %s\nURL: nar/%s.nar.zst\nCompression: zstd\nFileHash: sha256:%s\nFileSize: %s\nNarHash: %s\nNarSize: %s\nReferences: %s\n' \
        "$path" "$id" "$sum" "$(stat -c %s "$file")" "$(nix hash convert --to nix32 --hash-algo sha256 "$hash" | sed 's/^\(sha256:\)\?/sha256:/')" "$size" "$references"
      [[ -z $ca ]] || printf 'CA: %s\n' "$ca"; } >"$2/$id.narinfo"
}
export -f piece
tr '\n' '\0' <"$work/own" | xargs -0 -P "$(nproc)" -I{} bash -c 'set -euo pipefail; piece "$1" "$2"' _ {} "$work/made"
(($(wc -l <"$work/own") < 1000)) || fails "Too many pieces: something is not being found in the official store"
[[ $(ls "$work/made"/*.narinfo | wc -l) = $(wc -l <"$work/own") ]] || fails "Some piece is missing"
tar --sort=name --mtime=@1 --owner=0 --group=0 --numeric-owner -C "$work/made" -cf "$out/pieces.tar" .

# ── what computers read first ──
sum() { sha256sum "$1" | cut -d' ' -f1; }
revision=$(jq -r '.nodes[.nodes[.root].inputs.nixpkgs].locked.rev' flake.lock)
jq -s --arg version "$version" --arg revision "$revision" --arg s "$(sum "$out/sources.tar.gz")" --arg p "$(sum "$out/pieces.tar")" --argjson size "$(stat -c %s "$out/pieces.tar")" '{
    version: $version,
    nixpkgs: {revision: $revision, url: "https://github.com/NixOS/nixpkgs/archive/\($revision).tar.gz"},
    sources: {file: "sources.tar.gz", sha256: $s}, pieces: {file: "pieces.tar", sha256: $p, size: $size},
    history: (sort_by(.version | split(".") | map(tonumber)) | reverse)}' releases/*.json >"$out/release.json"
echo "NakarOS $version: $(wc -l <"$work/own") pieces, $(du -h "$out/pieces.tar" | cut -f1) · $out"

[[ $publish = --publish ]] || exit 0
jq -r '.text.en | .summary, ({attention: "Before you update", new: "New", better: "Better", fixed: "Fixed"} as $n | $n | keys_unsorted[] as $k | ($o[0].text.en[$k] // []) | select(length > 0) | "\n### \($n[$k])", (.[] | "- " + .))' \
    --slurpfile o "$notes" "$notes" >"$work/notes.md"
gh release create "v$version" --repo "$repo" --target "$(git rev-parse HEAD)" --title "NakarOS $version" --notes-file "$work/notes.md" \
    "$out/release.json" "$out/sources.tar.gz" "$out/pieces.tar"
