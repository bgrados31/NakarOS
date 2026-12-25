#!/usr/bin/env bash
# Tests for `nakar mode`: light, dark, and automatic, without touching anything belonging to the user.   NAKAR_BIN=… tests/desktop/mode.sh
set -u; bin=$(realpath "${NAKAR_BIN:-$(command -v nakar)}"); d=$(mktemp -d); trap 'rm -rf -- "${d:?}"' EXIT; bad=0
export HOME=$d XDG_STATE_HOME=$d/state; e=$d/state/nakar; mkdir "$d/bin"
for p in dconf plasma-apply-colorscheme; do printf '#!/bin/sh\necho "$0 $*" >>"%s/notices"\n' "$d" >"$d/bin/$p"; chmod +x "$d/bin/$p"; done; export PATH="$d/bin:$PATH"
es() { if [[ $2 == "$3" ]]; then echo "  ✔ $1"; else echo "  ✘ $1: «$2», expected «$3»"; bad=1; fi; }
now() { cat "$e/mode-now"; }; notices() { sleep .15; wc -l 2>/dev/null <"$d/notices" || echo 0; }
es "with nothing set, light" "$("$bin" mode show | tr -d '{}' | tr , '\n' | sort | paste -sd,)" '"day":"06:30","mode":"light","night":"19:00","now":"light"'
"$bin" mode apply; es "apply writes the right one" "$(now)" light; es "without notifying anyone the first time" "$(notices)" 0
"$bin" mode dark; es "dark" "$(now)" dark; es "notifies the others" "$(notices)" 2
before=$(stat -c %Y%i "$e/mode-now"); "$bin" mode apply; es "apply touches nothing if unchanged" "$(stat -c %Y%i "$e/mode-now")$(notices)" "${before}2"
"$bin" mode toggle; es "toggle" "$(now)" light
h() { date -d "$1" +%H:%M; }
"$bin" mode auto "$(h '-1 hour')" "$(h '+1 hour')"; es "automatic, at night" "$(now)" dark
"$bin" mode auto "$(h '+1 hour')" "$(h '-1 hour')"; es "automatic, during the day" "$(now)" light
"$bin" mode toggle; es "toggle stops being automatic" "$("$bin" mode show | grep -o '"mode":"[a-z]*"')" '"mode":"dark"'
"$bin" mode auto 25:00 06:00 2>/dev/null; es "a bad time is not saved" "$?$(grep -o '25:00' "$e/mode")" 1
mkdir -p "$d/login" "$d/.config"; export NAKAR_INPUT=$d/login XDG_CONFIG_HOME=$d/.config; said() { grep -o '"twelve":[a-z]*' "$d/login/$(id -un)"; }
"$bin" mode apply; es "the login screen: the time as the language does" "$(said)" ""
printf '[Formats]\nuse24h=false\n[Other]\nuse24h=true\n' >"$d/.config/plasma-localerc"; "$bin" mode apply; es "the login screen: 12 hours" "$(said)" '"twelve":true'
sed -i 's/=false/=true/' "$d/.config/plasma-localerc"; "$bin" mode apply; es "the login screen: 24 hours" "$(said)" '"twelve":false'
echo rubbish >"$e/mode"; "$bin" mode apply; es "a corrupted file falls back to light" "$(now)" light
exit $bad
