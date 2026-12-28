# NEEDS: SESSION_ENV="NAKAR_RECORDER=$PWD/rehearsal/recorder.sh"
# Custom screenshots: panel, selector with measures/magnifier/keyboard/last area, corner thumbnail, save, annotate (irreversible blackout).
konsole --separate --nofork -e sleep 55 >/dev/null 2>&1 &
sleep 1.0

# ── capture panel ──
ipc panel open capture
check "opens the capture panel" '"panel":"capture"'
sleep .7; photo panel-capture

# ── interactive area selector with measurements, magnifier and keyboard ──
ipc capture start zone
check "opens the custom capture selector" '"active":true' ipc capture status
sleep .5
drag 320 180 960 560 29          # with Ctrl, it stays to be corrected
sleep .3
# Nudge 10 px right with Shift+Right arrow and widen with Alt+Right arrow
key 42+106 56+106
relocate 680 390; sleep .4
photo picker-zone

# Confirm with Enter -> the corner thumbnail appears
key 28; sleep .7
check "closes the selector and shows the corner thumbnail" '"kind":"image"' ipc capture status
photo thumbnail-corner

# It is kept in Pictures/Screenshots by itself
check "saves the screenshot to disk" '"saved":true' ipc capture status
SAVED=$(ipc capture status | jq -r '.toast.path')
test -s "$SAVED" && ok "the saved PNG file exists" || ko "the saved PNG file exists" "$SAVED"

# Repeat last area
ipc capture dismiss; sleep .3
ipc capture repeat; sleep .7
check "repeats the last captured area" '"kind":"image"' ipc capture status

# The whole screen, from the selector: what was there, without the selector in it, and the last area is still the same
zone() { cat "$HOME/.local/state/nakar/capture-zone.json"; }; Z=$(zone)
echo "$Z" | grep -qE '"screen":"[^"]+"' && ok "the last area remembers its screen" || ko "the last area remembers its screen" "$Z"
ipc capture dismiss; sleep .5; photo no-picker; ipc capture start screen; check "the selector, with the screen" '"active":true,"mode":"screen"' ipc capture status; sleep .4; key 28; sleep .5
check "the whole screen" '"kind":"image"' ipc capture status
python3 -c '
import sys
from PIL import Image, ImageChops
a, b = (Image.open(p).convert("RGB") for p in sys.argv[1:])
w, h = a.size
# the top bar has the clock: only what is under it
d = ImageChops.difference(a, b).crop((0, 80, w, h)).convert("L").point(lambda v: 255 * (v > 24)) if a.size == b.size else None
sys.exit(d is None or sum(d.histogram()[255:]) > w * h * .002)' "$OUT/no-picker.png" "$(ipc capture status | jq -r .toast.path)" && ok "without the selector in it" || ko "without the selector in it" "$(ipc capture status)"
[ "$Z" = "$(zone)" ] && ok "and the last area stays" || ko "and the last area stays" "$(zone)"

# Open the annotation editor over the screenshot
ipc capture annotate
sleep 1.4
check "opens the annotation editor window" '"app":"org.nakar.capture"' ipc windows list
# Draw arrow, switch to number and place a number
drag 480 320 720 460
key 6; sleep .2
click 620 340; sleep .3
photo editor-annotations
# Close editor
key 1; sleep .4

# ── recording (a pretend recorder: the real one is in tests/recorder) ──
ipc panel open capture; sleep .6
click 855 42; sleep .3; photo panel-video; ipc panel open capture
ipc capture start record-window; sleep 1
check "chooses a window to record" '"mode":"record-window"' ipc capture status
relocate 700 400; sleep .3; photo picker-window
click 700 400; sleep .8
check "and records it" '"recording":true' ipc capture status
grep -q '|window={\?[0-9a-f-]*}\?|true|false|' "$HOME/recorded" && ok "that window, without microphone" || ko "that window, without microphone" "$(cat "$HOME/recorded")"
sleep 1.2; photo recording
ipc capture pauseRecording; check "pauses" '"paused":true' ipc capture status
at=$(ipc capture status | jq .recordSeconds); sleep 1.3
[ "$at" = "$(ipc capture status | jq .recordSeconds)" ] && ok "and the clock waits" || ko "and the clock waits" "$at"; photo recording-paused
ipc panel open capture; sleep .6; photo panel-recording; key 1; sleep .3
ipc capture pauseRecording; check "goes on" '"paused":false' ipc capture status
key 125+42+19; check "the same keys finish it" '"kind":"video"' ipc capture status; sleep .3; photo recorded
ipc capture dismiss
key 125+42+19; check "Meta+Shift+R, an area" '"active":true,"mode":"record"' ipc capture status; sleep .4; key 3; check "2, a window" '"mode":"record-window"' ipc capture status
key 5; check "4, back to photos" '"mode":"window"' ipc capture status; key 1
sleep .3; key 125+42+19; check "again an area" '"active":true,"mode":"record"' ipc capture status; sleep .4
drag 320 200 1080 620; sleep .3; photo picker-area-video; key 28; sleep .8
check "Enter records it" '"recording":true' ipc capture status
grep -q '|3[12][0-9],[12][0-9][0-9] 7[56][0-9]x4[12][0-9]|true|false|' "$HOME/recorded" && ok "only that area" || ko "only that area" "$(cat "$HOME/recorded")"
ipc capture stopRecording; check "and it is saved" '"kind":"video"' ipc capture status
# The sides can be dragged too, and the whole screen is framed
ipc capture dismiss; ipc capture start zone; check "an area once more" '"active":true' ipc capture status; sleep .4
drag 400 250 900 600 29; sleep .2; drag 900 420 1000 420; sleep .3; photo picker-side; key 28; sleep .8
check "a side can be stretched" '"w":60[0-9],' ipc capture status
ipc capture dismiss; ipc capture start screen; check "the whole screen" '"mode":"screen"' ipc capture status; photo picker-screen; key 1
