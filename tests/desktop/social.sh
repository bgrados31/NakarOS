#!/usr/bin/env bash
# Social from one computer to another: Ana starts the circle, Luis comes with her code and Eva by name. The cloud is the real one, running here
# (`wrangler dev`); the sign-in of Clerk is a stand-in (`social-door.mjs`).
# Usage: NAKAR_BIN=… tests/desktop/social.sh
set -uo pipefail
source "$(dirname "$0")/../language.sh"; cd "$(dirname "$0")/../.."
source tests/desktop/social-cloud.sh
bin=${NAKAR_BIN:?}; work=$(mktemp -d); fails=0
trap 'kill $(jobs -p) 2>/dev/null; wait 2>/dev/null; rm -rf -- "$work"' EXIT
cloud "$work" || exit 1; export NAKAR_DATA=$PWD NAKAR_BIN=$bin
as() { local w=$work/$1; shift; mkdir -p "$w"; env HOME="$w" XDG_CONFIG_HOME="$w/.config" XDG_DATA_HOME="$w/.local/share" XDG_CACHE_HOME="$w/.cache" XDG_STATE_HOME="$w/.local/state" DBUS_SESSION_BUS_ADDRESS="unix:path=$work/nobus" "$@" 2>&1; }
at() { local w=$1; shift; as "$w" "$bin" desktop "$@"; }
social() { local w=$1; shift; at "$w" social "$@" | tail -1; }
says() { local w=$1 v=$2; shift 2; social "$w" "$@" <<<"$v"; }
ok() { echo "✔ $1"; }
ko() { echo "✘ $1: ${2:0:400}"; fails=$((fails + 1)); }
check() { local l=$1 want=$2 o; shift 2; o=$("$@"); [[ $o =~ $want ]] && ok "$l" || ko "$l" "$o"; }
no() { local l=$1 want=$2 o; shift 2; o=$("$@"); [[ $o =~ $want ]] && ko "$l" "$o" || ok "$l"; }
soon() { local l=$1 want=$2 o; shift 2; for ((i = 0; i < 40; i++)); do o=$("$@"); [[ $o =~ $want ]] && { ok "$l"; return; }; sleep .25; done; ko "$l" "$o"; }
is() { [[ $2 == "$3" ]] && ok "$1" || ko "$1" "$2, wanted $3"; }
comes() { local w=$1; jq -nc --arg s "$2" --arg n "$3" '{sub:$s,name:$n}' >"$work/who"; social "$w" enter; }
starts() { comes "$1" "$1" "$2" >/dev/null; says "$1" "{\"name\":\"$2\",\"user\":\"$1\",\"pin\":\"402918\"}" create; }
listen() { as "$1" "$bin" desktop social listen >"$work/$1.log" 2>&1 & }
silk=$PWD/themes/tide/wallpapers; hers=$work/ana/.local/share/nakar his=$work/luis/.local/share/nakar

check "starts with nobody" '"friends":\[\].*"me":null' social ana list
check "without coming in there is nothing to do" 'inicia sesión' social ana invite
echo '{"sub":"ana","no":"access_denied"}' >"$work/who"; check "whoever says no in the page does not come in" 'No diste permiso' social ana enter
check "signs in with Google, and it knows her name" '"name":"Ana".*"user":null' comes ana ana Ana
check "the PIN can't be a silly one" 'adivinar' says ana '{"name":"Ana","user":"ana","pin":"123456"}' create
words=$(says ana '{"name":"Ana","user":"ana","pin":"402918"}' create | jq -r .words)
is "and gets twelve words" "$(wc -w <<<"$words")" 12
[[ ! -e $work/ana/.config/nakar/social/ticket ]] && ok "what Clerk gave is thrown away" || ko "what Clerk gave is thrown away" ""
check "nobody shares until they are accepted" 'aceptarte' social ana invite
check "the first one needs the key of the house" 'No se pudo' says ana '{"root":"other"}' found; check "and with it starts the circle" '"ok":true' says ana '{"root":"first"}' found
is "only she can read who she is" "$(stat -c %a "$work/ana/.config/nakar/social/key" "$work/ana/.config/nakar/social/state.json" | tr '\n' ' ')" "600 600 "

echo "{\"name\":\"Calm\",\"day\":\"$silk/silk.jpg\",\"night\":\"$silk/abyss.jpg\"}" | at ana gallery create wallpaper >/dev/null
at ana themes create tide "Violet night" >/dev/null; echo '{"accent":"#7a4dff"}' | at ana themes edit violet-night >/dev/null
head -c 24000000 /dev/urandom >"$hers/themes/violet-night/big.mp4"; mkdir "$hers/themes/violet-night/lib"; echo 'Item {}' >"$hers/themes/violet-night/lib/A.qml"; echo 'echo' >"$hers/themes/violet-night/lib/run"; chmod +x "$hers/themes/violet-night/lib/run"

listen ana
code=$(social ana invite | jq -r .code); [[ $code = nakar-* && ${#code} -lt 100 ]] && ok "invites with a short code" || ko "invites with a short code" "$code"
comes luis luis Luis >/dev/null; check "a name already taken is not given twice" 'ya está cogido' says luis '{"name":"Luis","user":"Ana","pin":"402918"}' create
check "Luis comes in" '"words"' says luis '{"name":"Luis","user":"luis","pin":"402918"}' create
check "a cut code says so" 'no está completo' says luis "{\"whom\":\"${code:0:60}\"}" join
check "one's own code is not for oneself" 'eres tú' says ana "{\"whom\":\"$code\"}" join
check "he asks with the code" '"name":"Ana"' says luis "{\"whom\":\"$code\"}" join
starts eva Eva >/dev/null; check "which works only once" 'ya se usó' says eva "{\"whom\":\"$code\"}" join
soon "Ana finds out by herself" '"bond":"asks".*"name":"Luis".*"user":"luis"' social ana list
luis=$(social ana list | jq -r .friends[0].id); ana=$(social luis list | jq -r .friends[0].id)
check "until she accepts, Luis sees nothing" '"bond":"waiting"' social luis look
listen luis
check "she accepts" '"ok":true' social ana welcome "$luis"; soon "and he finds out" '"bond":"friend"' social luis list

check "shares with him" '"version":1' says ana "{\"to\":[\"$luis\"]}" share wallpaper calm
check "and a theme" '"fresh":true' says ana "{\"to\":[\"$luis\"],\"notes\":\"La primera\"}" share theme violet-night
soon "he sees them by himself" 'violet-night' social luis list
check "with their photos" 'previews/[^"]*\.jpg' social luis list
check "gets the wallpaper" '"id":"calm"' social luis get "$ana" wallpaper calm; [[ -s $his/wallpapers/calm/night.jpg ]] && ok "with its night" || ko "with its night" ""
check "and the theme" '"id":"violet-night"' social luis get "$ana" theme violet-night
one() { (cd "$1/themes/violet-night"; find . -type f ! -name theme.json -exec sha256sum {} + | sort -k2); }
is "which arrives identical" "$(one "$his" | sha256sum)" "$(one "$hers" | sha256sum)"
[[ -x $his/themes/violet-night/lib/run && ! -x $his/themes/violet-night/lib/A.qml ]] && ok "with what runs, able to run" || ko "with what runs, able to run" ""
[[ $(stat -c %Y "$his/themes/violet-night/lib/A.qml") -gt 1700000000 ]] && ok "and today's date" || ko "and today's date" "$(stat -c %y "$his/themes/violet-night/lib/A.qml")"
check "what is from a friend is not shared as one's own" 'de otra persona' says luis "{\"to\":[\"$ana\"]}" share theme violet-night

# versions
used() { social ana look | jq .space.used; }
before=$(used); check "the same again is not a new version" '"fresh":false.*"version":1' says ana "{\"to\":[\"$luis\"]}" share theme violet-night
echo 'Item { }' >"$hers/themes/violet-night/lib/A.qml"
check "a change is" '"version":2' says ana "{\"to\":[\"$luis\"],\"notes\":\"Un detalle\"}" share theme violet-night
grown=$(($(used) - before)); ((grown > 0 && grown < 9000000)) && ok "and only what changed goes up ($grown bytes)" || ko "and only what changed goes up" "$grown"
soon "Luis finds out" '"newer":true' social luis list; check "with what is new" 'Un detalle' social luis list
n=$(at luis social get "$ana" theme violet-night | grep -c progress); check "gets it" 'Item \{ \}' cat "$his/themes/violet-night/lib/A.qml"; ((n <= 5)) && ok "bringing only a few pieces" || ko "bringing only a few pieces" "$n"
is "in the place of the one before" "$(ls "$his/themes")" violet-night
check "and can go back" '"id":"violet-night"' social luis get "$ana" theme violet-night 1; check "to the one before" '^Item \{\}' cat "$his/themes/violet-night/lib/A.qml"
social luis auto "$ana" on >/dev/null; echo 'Item { x: 3 }' >"$hers/themes/violet-night/lib/A.qml"; says ana "{\"to\":[\"$luis\"]}" share theme violet-night >/dev/null
soon "or lets them come in on their own" 'x: 3' cat "$his/themes/violet-night/lib/A.qml"

# only with whom one chooses, and only between the two
check "nobody is called that" 'No hay nadie' says eva '{"whom":"@nobody"}' join; check "Eva asks by name" '"name":"ana"' says eva '{"whom":"@Ana"}' join; soon "and Ana finds out" 'Eva' social ana list
eva=$(social ana list | jq -r '.friends[] | select(.name == "Eva").id'); social ana welcome "$eva" >/dev/null; listen eva; soon "and comes in" '"bond":"friend"' social eva list
no "but does not see what is not for her" 'violet-night' social eva look
check "stops sharing one" '"ok":true' social ana unshare wallpaper calm; no "and it is no longer there" '"id":"calm"' social luis look; [[ -d $his/wallpapers/calm ]] && ok "but what he got is his" || ko "but what he got is his" ""
check "Luis changes his name" '"ok":true' says luis '{"name":"Lucho"}' rename; soon "and his friends see it" '"name":"Lucho"' social ana list; says luis '{"name":"Luis"}' rename >/dev/null; soon "and back" '"name":"Luis"' social ana list
no "the cloud can't read any of it" 'violet|Lucho|Un detalle|7a4dff|402918' grep -raoE 'violet-night|Lucho|Un detalle|7a4dff|402918' "$work/cloud"

# another computer
check "wrong words open nothing" 'doce palabras' says new '{"words":"uno dos tres"}' restore
comes new ana Ana >/dev/null; check "signing in on another computer says who it is" '"user":"ana"' comes new ana Ana
check "with a wrong PIN it does not open" 'no es tu PIN' says new '{"pin":"000001"}' open
check "with hers, Ana is back" '"name":"Ana"' says new '{"pin":"402918"}' open; check "with her friends and what she shares" '"name":"Luis".*"shares":\[\{"id":"violet-night"' social new list
check "the computer before is no longer attended to" 'en otro equipo' social ana invite; check "until she comes back to it" '"ok":true' social ana here; check "and all is well" 'nakar-' social ana invite; listen ana
check "the twelve words do the same" '"name":"Ana"' says old "{\"words\":\"$words\"}" restore; social ana here >/dev/null; listen ana
echo '{"sub":"eva"}' >"$work/who"; check "nobody takes the account of another" 'es de otra persona' social ana link; echo '{"sub":"ana2","name":"Ana"}' >"$work/who"; check "moves to another account" '"ok":true' social ana link; check "which is hers now" '"user":"ana"' comes fresh ana2 Ana; check "and not the one before" '"user":null' comes fresh ana Ana; echo '{"sub":"ana"}' >"$work/who"; social ana link >/dev/null
check "changes the PIN" '"ok":true' says ana '{"pin":"otro pin"}' pin; comes third ana Ana >/dev/null; for i in 1 2 3 4; do says third '{"pin":"402918"}' open >/dev/null; done
check "after several tries one has to wait" 'Demasiados' says third '{"pin":"402918"}' open; check "even with the right one" 'Demasiados' says third '{"pin":"otro pin"}' open
echo '{"sub":"ana","client":"other"}' >"$work/who"; check "what Clerk gives to another app is worth nothing" 'tardó demasiado' social third enter
echo '{"sub":"ana","lasts":-5}' >"$work/who"; check "nor what has expired" 'tardó demasiado' social third enter
check "takes Luis out" '"ok":true' social ana remove "$luis"; soon "he finds out" '"bond":"gone"' social luis list; check "and gets nothing else" 'ya no comparte' social luis get "$ana" theme violet-night
check "Eva starts over because she forgot her PIN" '"words"' bash -c ":; $(declare -f as at social says comes); work=$work bin=$bin; comes lost eva Eva >/dev/null; says lost '{\"name\":\"Eva\",\"user\":\"eva\",\"pin\":\"771204\",\"again\":true}' create"
check "and leaves a computer" '"ok":true' social luis leave; [[ ! -e $work/luis/.config/nakar/social && -d $his/themes/violet-night ]] && ok "keeping what she got" || ko "keeping what she got" ""
is "nothing is left halfway" "$(find "$work"/ana/.cache/nakar/social \( -name '.get-*' -o -name '.share-*' -o -path '*/part/*' \) | wc -l)" 0
echo "$fails failed"; exit $((fails > 0))
