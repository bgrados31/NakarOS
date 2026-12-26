# The pointer a theme brings: worn with it, gone with it, and never over the one the person picked.
rc=$HOME/.config/kcminputrc; now() { grep cursorTheme "$rc" || echo usual; }; links() { ls -l "$HOME/.local/share/icons" 2>/dev/null; echo .; }
for t in one two; do mkdir -p "$HOME/$t/hand/cursors"; echo x >"$HOME/$t/hand/cursors/default"; echo "{\"api\":1,\"name\":\"$t\",\"cursor\":\"hand\"}" >"$HOME/$t/theme.json"; done
printf '[Icon Theme]\nName=The hand of one\n' >"$HOME/one/hand/index.theme"
timeout 20 dbus-monitor --session "interface='org.kde.KGlobalSettings'" >"$OUT/pointer.txt" 2>&1 & sleep .4
ipc theme set "$HOME/one" >/dev/null; check "the theme puts its pointer" 'cursorTheme=nakar-theme-one' now; check "among the ones of the person" "nakar-theme-one -> $HOME/one/hand" links
check "with its name in Settings" 'The hand of one' nakar settings appearance
check "and the desktop is told to change it now" 'notifyChange.*int32 5' tr '\n' ' ' <"$OUT/pointer.txt"
ipc theme set "$HOME/two" >/dev/null; check "another theme, its own" 'cursorTheme=nakar-theme-two' now; no "and the first is not left behind" nakar-theme-one links
ipc theme set tide >/dev/null; check "without one, the usual pointer" usual now; no "and nothing is left" nakar-theme links
sed -i '/cursorTheme/d' "$rc" 2>/dev/null; printf '[Mouse]\ncursorTheme=Mine\n' >>"$rc"; ipc theme set "$HOME/one" >/dev/null; sleep .8; check "the one the person picked stays" 'cursorTheme=Mine' now
echo '{"api":1,"name":"Bad","cursor":"../hand"}' >"$HOME/one/theme.json"; ipc theme set "$HOME/one" >/dev/null; check "a folder out of the theme is refused" '"error":"[^"]' ipc theme status
