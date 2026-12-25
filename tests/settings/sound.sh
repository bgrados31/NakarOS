#!/usr/bin/env bash
# Settings › Sound against a real PipeWire of its own, with pretend devices: it never sees the ones of this computer.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"
cd "$(dirname "$0")/../.."
work=$(mktemp -d); trap 'rm -rf -- "$work"' EXIT
mkdir -m700 "$work/run" "$work/config"
support=$(bash tests/support.sh)
systemd-run --user --wait --pipe --collect --quiet --working-directory="$PWD" -p RuntimeMaxSec=60 -p TimeoutStopSec=3 \
    env -i LANG="$LANG" LC_ALL="$LANG" NAKAR_LANGUAGES="$NAKAR_LANGUAGES" PATH="$support:$PATH" HOME="$work" XDG_RUNTIME_DIR="$work/run" \
    XDG_CONFIG_HOME="$work/config" XDG_STATE_HOME="$work/state" PIPEWIRE_RUNTIME_DIR="$work/run" PULSE_SERVER="unix:$work/run/pulse/native" \
    dbus-run-session -- bash -u -s -- "${NAKAR:?path to the nakar program is missing}" <<'SESSION'
nakar=$1; bad=0
wait_until() { for ((i=0;i<80;i++)); do "$@" >/dev/null 2>&1 && return 0; sleep .1; done; return 1; }
is() { if jq -e "$2" >/dev/null 2>&1 <<<"$R"; then echo "  ✔ $1"; else echo "  ✘ $1"; jq -c . <<<"$R" | cut -c1-900; bad=1; fi; }
does() { R=$(echo "$2" | "$nakar" settings sound "$1" | tail -1); }
pipewire >"$HOME/pw.log" 2>&1 & wait_until test -S "$XDG_RUNTIME_DIR/pipewire-0"
wireplumber -p policy >"$HOME/wp.log" 2>&1 &      # links only: it discovers nothing
pipewire-pulse >"$HOME/pulse.log" 2>&1 & wait_until pactl info || { tail "$HOME"/*.log; exit 1; }
for n in speakers headset; do pactl load-module module-null-sink sink_name=$n sink_properties=device.description=$n >/dev/null; done
pactl load-module module-remap-source master=headset.monitor source_name=mic >/dev/null
pactl load-module module-remap-source master=speakers.monitor source_name=other >/dev/null
pactl set-default-sink speakers; pactl set-default-source mic
tone() { ffmpeg -v error -re -f lavfi -i sine=frequency=440:sample_rate=48000 -f pulse -name "$2" -device "$1" test & }
tone speakers Song; song=$!; sleep .8
does show '{}'
is "sees the devices" '[.outputs[].name] == ["speakers","headset"] and (.outputs[0].default)'
is "and the microphones, not what the speakers play" '[.inputs[].name] == ["mic","other"]'
is "an app that plays, and where" '(.streams|length) == 1 and .streams[0].output == .outputs[0].id'
id=$(jq -r '.streams[0].id' <<<"$R"); two=$(jq -r '.outputs[1].id' <<<"$R"); mic=$(jq -r '.inputs[1].id' <<<"$R")
does output '{"volume":0.6}'; is "volume" '.outputs[0].volume == 0.6'
does output '{"balance":-0.5}'; is "balance to the left" '.outputs[0].balance == -0.5 and .outputs[0].volume == 0.6'
does output '{"volume":0.8}'; is "the balance stays when the volume changes" '.outputs[0].volume == 0.8 and (.outputs[0].balance + 0.5 | fabs) < 0.02'
does restore '{}'; is "restore puts it in the middle" '.outputs[0].balance == 0'
does app "{\"id\":\"$id\",\"output\":\"$two\"}"; is "an app goes to another device" ".streams[0].output == \"$two\" and .outputs[0].default"
does app "{\"id\":\"$id\",\"volume\":0.3,\"muted\":true}"; is "its own volume" '.streams[0].volume == 0.3 and .streams[0].muted'
does output "{\"id\":\"$two\",\"default\":true}"; is "another output" '.outputs[1].default and (.outputs[0].default | not)'
does input "{\"id\":\"$mic\",\"default\":true}"; is "another microphone" '.inputs[1].default'
does output '{"id":"9999","default":true}'; is "one that is not there says so" '.error != null'
parecord --client-name=Call --device=mic /dev/null & call=$!; sleep .6
does show '{}'; is "who listens to the microphone" '[.listening[].name] == ["Call"]'; kill $call
# Live: the level of the microphone, and what changes outside
tone headset Voice; loud=$!;      # another name: the server remembers that Song was silenced
 pactl set-default-source mic; sleep .5
coproc LIVE { "$nakar" settings listen; }
exec {out}<&"${LIVE[0]}"
echo '{"id":1,"do":"sound.listen"}' >&"${LIVE[1]}"
R=$(timeout 3 grep -m6 '"id":1' <&$out | jq -sc '[.[] | select(.chunk != null) | .chunk]'); is "the level moves" '(length) > 3 and (max) > 40 and (max) <= 100'
echo '{"id":1,"cancel":true}' >&"${LIVE[1]}"; kill $loud; sleep .5
R=$(pactl -f json list source-outputs | jq '[.[] | select(.properties["application.name"] == "NakarOS")] | length'); is "and stops listening when told" '. == 0'
echo '{"id":2,"do":"sound.follow"}' >&"${LIVE[1]}"; sleep .6; pactl set-sink-volume speakers 25%
R=$(timeout 3 grep -m1 '"id":2' <&$out); is "what changes outside arrives" '[.chunk.outputs[].volume] | index(0.25) != null'
kill $song $LIVE_PID 2>/dev/null
exit $bad
SESSION
