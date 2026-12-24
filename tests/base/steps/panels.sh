# A theme without its own panels or notifications: base provides them, and they work the same.
check "Tide draws its own" '"panels":"theme"' ipc theme status
cp -r --no-preserve=mode "$NAKAR_DATA/base/template" "$HOME/fresh"; ipc theme set "$HOME/fresh"
check "with a new theme base provides them" '"panels":"base"' ipc theme status; sleep 1
click 1279 834; check "the computer, in the dock, opens control" '"panel":"control"'; sleep .8; photo control
key 1; check "Esc closes it" '"panel":""'
click 1365 834; check "the time opens the day" '"panel":"today"'; sleep .8; photo today
click 300 300; check "a click outside closes it" '"panel":""'
panel session; photo session; key 1; check "Esc closes the session" '"panel":""'
notifies Correo '' 'Ha llegado algo' 'Un texto corto'; check "the notification pops up" '"fresh":1' ipc notices status; sleep .8; photo notice
click 1150 50; check "a click on the notification dismisses it" '"fresh":0' ipc notices status
click 1279 834; check "without a notification, clicks reach the desktop" '"panel":"control"'; key 1
jq '.panels = "si"' "$HOME/fresh/theme.json" >"$HOME/n" && mv "$HOME/n" "$HOME/fresh/theme.json"; ipc theme set "$HOME/fresh"
check "an invalid \"panels\" is reported" 'panels' ipc theme status
