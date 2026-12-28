# Super+X: the person's terminal, or the small one of a theme that draws it.
now() { ipc panel typed; }
key 125+45; check "Super+X opens the terminal" org.nakar.terminal ipc windows list; no "and no panel" '"panel":"terminal"'
mkdir -p "$HOME/some"
echo 'import QtQuick; Item { id: r; required property var nakar; Connections { target: r.nakar.terminal; function onEnded(c) { console.info("ENDED", c) } } }' >"$HOME/some/Panels.qml"
echo '{"api":1,"name":"Some","views":{"panels":"Panels.qml"},"draws":["terminal"],"panels":false}' >"$HOME/some/theme.json"; ipc theme set "$HOME/some" >/dev/null; sleep .4
key 125+45; check "with a theme that draws it, its panel" '"panel":"terminal"'
ipc panel type 'mkdir -p cosas && cd cosas && echo hecho; exit 3'; check "it runs there and remembers the folder" '"folder":"~/cosas","lines":\["asked mkdir[^,]*","said hecho","wrong' now
ended() { grep -o 'ENDED.*' "$OUT/shell.log" | tail -1; }; check "and the theme hears how it ended" 'ENDED 3' ended
ipc panel type exit; check "exit closes it" '"panel":""'
# The colours of the theme in the person's terminal, and back to ours without it
f=$HOME/.local/share/konsole; mkdir -p "$HOME/some/pictures"; cp "$REPO/themes/tide/wallpapers/"*.jpg "$HOME/some/pictures/" 2>/dev/null; pic=$(ls "$HOME/some/pictures" | head -1)
look() { jq -n --arg i "pictures/$pic" --argjson n "$1" '{api:1,name:"Some",terminal:{background:"#102030",text:"#e0e0e0",cursor:"#ff0000",image:$i,strength:.5,colors:[range($n)|"#808080"]}}' >"$HOME/some/theme.json"; ipc theme set "$HOME/some" >/dev/null; }
look 16; check "the terminal takes the colours of the theme" 'Color=16,32,48' cat "$f/NakarOS.colorscheme"; check "with its picture" "Wallpaper=$HOME/some/pictures/$pic" cat "$f/NakarOS.colorscheme"; check "and its cursor" 'CustomCursorColor=255,0,0' cat "$f/NakarOSTheme.profile"; check "which is the one it opens with" 'DefaultProfile=NakarOSTheme' cat "$HOME/.config/konsolerc"
ipc theme set tide >/dev/null; for i in $(seq 40); do [[ -e $f/NakarOSTheme.profile ]] || break; sleep .1; done; [[ -e $f/NakarOS.colorscheme || -e $f/NakarOSTheme.profile ]] && ko "still there" "$(ls "$f")" || ok "without that theme, ours again"; no "and the usual profile" DefaultProfile cat "$HOME/.config/konsolerc"
look 15; check "half a look is refused" 'terminal' ipc theme status
