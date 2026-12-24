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
