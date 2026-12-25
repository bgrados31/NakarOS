# NEEDS: LIMIT=80
# The frame a theme gives to the windows, and the light of the one in front (windows/): what it says reaches KWin already checked, and it rests when nobody looks.
T=$HOME/.local/share/nakar/themes/probe; mkdir -p "$(dirname $T)"; cp -r "$NAKAR_DATA/themes/tide" $T
sets() { jq "$1" $T/theme.json >$T/t && cp $T/t $T/theme.json; ipc theme set $T; }
worn() { sed -n '/^\[Nakar\]/,/^\[[^N]/p' $HOME/.config/kwinrc; }
grep -q ^Light= $HOME/.config/kwinrc && ko "there is light without asking for it" || ok "without a theme that asks for it, there is no light"
sets '.windows={title:{color:"#0f1923",text:"accent",align:"left"},border:{width:2,color:["#12324a","accent"],turn:9},glow:{range:22,colors:["#4fd8ff33"]},current:{color:"#4fd8ff",lap:11},corners:{color:"#e8f4f8",out:6}}'
check "the title bar wears the color of the theme" 'BarColor=#0f1923' worn
check "and its text, one of its palette" 'BarText=#[0-9a-f]*' worn
check "the gradient, the glow, the current and the corners arrive" 'Light=.*"around":\["#4fd8ff33"\].*"border":\["#12324a","#[0-9a-f]*"\].*"corners":.*"current":.*"turn":9' worn
check "and they move" 'Light=.*"still":false' worn
kwrite >/dev/null 2>&1 & W=$!; check "a window opens" kwrite ipc windows list; sleep 1; photo light
ipc fake set power.profile '"saver"'; check "saving power, they hold still" 'Light=.*"still":true' worn
ipc fake set power.profile '"balanced"'; check "and then move again" 'Light=.*"still":false' worn
kill $W
sets '.windows.current.count=9'; check "too many are rejected" 'a forma de las ventanas' ipc theme status
sets 'del(.windows)'; sleep .6; check "and without them, everything as it was" '^0$' bash -c "grep -cE '^(Light|BarColor)=' $HOME/.config/kwinrc || true"
