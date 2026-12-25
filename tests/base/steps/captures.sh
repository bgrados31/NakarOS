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
drag 320 180 960 560
sleep .3
# Nudge 10 px right with Shift+Right arrow and widen with Alt+Right arrow
key 42+106 56+106
relocate 680 390; sleep .4
photo picker-zone

# Confirm with Enter -> the corner thumbnail appears
key 28; sleep .7
check "closes the selector and shows the corner thumbnail" '"kind":"image"' ipc capture status
photo thumbnail-corner

# Save to Pictures/Screenshots
ipc capture save
check "saves the screenshot to disk" '"saved":true' ipc capture status
SAVED=$(ipc capture status | jq -r '.toast.path')
test -s "$SAVED" && ok "the saved PNG file exists" || ko "the saved PNG file exists" "$SAVED"

# Repeat last area
ipc capture dismiss; sleep .3
ipc capture repeat; sleep .7
check "repeats the last captured area" '"kind":"image"' ipc capture status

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
click 855 42; sleep .3; photo panel-video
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
key 125+42+19; check "Meta+Shift+R, an area" '"active":true,"mode":"record"' ipc capture status; key 3; check "2, a window" '"mode":"record-window"' ipc capture status
key 5; check "4, back to photos" '"mode":"window"' ipc capture status; key 1
sleep .3; key 125+42+19; check "again an area" '"active":true,"mode":"record"' ipc capture status; sleep .4
drag 320 200 1080 620; sleep .3; photo picker-area-video; key 28; sleep .8
check "Enter records it" '"recording":true' ipc capture status
grep -q '|3[12][0-9],[12][0-9][0-9] 7[56][0-9]x4[12][0-9]|true|false|' "$HOME/recorded" && ok "only that area" || ko "only that area" "$(cat "$HOME/recorded")"
ipc capture stopRecording; check "and it is saved" '"kind":"video"' ipc capture status
