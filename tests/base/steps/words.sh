# A theme brings its own texts in other languages. The tests run in Spanish.
mkdir -p "$HOME/speaks/languages" "$HOME/speaks/wallpapers"; cp "$NAKAR_DATA"/themes/tide/wallpapers/lagoon.jpg "$HOME/speaks/wallpapers/"
cat >"$HOME/speaks/Bar.qml" <<'Q'
import QtQuick
Item { required property var nakar; readonly property string said: [nakar.theme.text("Find a match"), nakar.theme.text("Open", "schedule"), nakar.theme.text("Open"), nakar.theme.text("Cancel"), nakar.theme.text("Nobody wrote this")].join("|"); onSaidChanged: console.info("SAID", said); Component.onCompleted: console.info("SAID", said) }
Q
echo '{"Find a match": "Buscar partida", "Open": {"": "Abrir", "schedule": "Abierto"}, "Harbour": "Puerto"}' >"$HOME/speaks/languages/es.json"
echo '{"api":1,"name":"Speaks","layout":{"bar":{"edge":"top","size":20}},"views":{"bar":"Bar.qml"},"wallpaper":"wallpapers/lagoon.jpg","wallpapers":[{"id":"a","name":"Harbour","day":"wallpapers/lagoon.jpg"}]}' >"$HOME/speaks/theme.json"
said() { grep -o 'SAID.*' "$OUT/shell.log" | tail -1; }
ipc theme set "$HOME/speaks" >/dev/null; check "the theme arrives" '"name":"Speaks","error":""' ipc theme status
check "its texts are in the language of the person, with their notes" 'Buscar partida|Abierto|Abrir|' said
check "what it does not bring comes from NakarOS, or stays as written" '|Cancelar|Nobody wrote this$' said
rm "$HOME/speaks/languages/es.json"; ipc theme set "$HOME/speaks" >/dev/null
check "without its file, in English" 'SAID Find a match' said
