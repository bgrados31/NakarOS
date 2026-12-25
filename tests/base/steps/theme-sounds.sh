# The sounds a theme brings: they take the place of ours, its views play the others, and the person can turn them off.
now() { ipc sounds status; }
mkdir -p "$HOME/some/sounds"; cp "$REPO/base/sounds/step.ogg" "$HOME/some/sounds/click.ogg"; cp "$REPO/base/sounds/done.ogg" "$HOME/some/sounds/mine.ogg"
theme() { echo "{\"api\":1,\"name\":\"Some\",\"sounds\":$1}" >"$HOME/some/theme.json"; ipc theme set "$HOME/some" >/dev/null; }
ipc sounds own notice; check "without a theme, ours" 'base/sounds/notice.ogg' now
theme '{"notice":"sounds/mine.ogg","click":"sounds/click.ogg"},"soundVolume":0.4'; check "the theme brings its own" '"names":\["notice","click"\],"on":true,"volume":0.4' now
ipc sounds play click; check "its views play them" "\"recent\":\[\"click\"\],\"file\":\"$HOME/some/sounds/click.ogg\"" now
ipc sounds play nothing; check "one it does not have plays nothing" '"recent":\["click"\]' now
notify-send Hello there; check "a notification sounds like the theme" 'some/sounds/mine.ogg' now
ipc sounds own error; check "and what it does not bring, like ours" 'base/sounds/error.ogg' now
ipc sounds turn false; ipc sounds play click; check "turned off, its views are silent" '"on":false.*base/sounds/error.ogg' now
ipc sounds volume 0.8; check "the person says how loud" '"volume":0.8' now; check "and it is kept" '"on":false,"volume":0.8' cat "$HOME/.local/state/nakar/theme-sounds.json"
theme '{"click":"../../out.ogg"}'; check "a file out of the theme is refused" '"error":"[^"]' ipc theme status
