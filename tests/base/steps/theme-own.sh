# What a theme brings of its own: its texts in other languages (the tests run in Spanish) and the wallpaper it starts with.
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

# It can start with one of its videos, until the person picks another
cp "$NAKAR_DATA"/themes/tide/wallpapers/spring-tide.{mp4,jpg} "$HOME/speaks/wallpapers/"
start() { echo '{"api":1,"name":"'"$1"'","wallpaper":"wallpapers/lagoon.jpg","wallpaperId":"'"$2"'","wallpapers":[{"id":"a","name":"Harbour","day":"wallpapers/lagoon.jpg"},{"id":"b","name":"Alive","day":"wallpapers/spring-tide.mp4"}]}' >"$HOME/speaks/theme.json"; ipc theme set "$HOME/speaks" >/dev/null; }
start Alive b; check "a theme can start with a video" '"file":"[^"]*spring-tide.mp4","still":"[^"]*spring-tide.jpg"' ipc wallpaper status
ipc wallpaper set theme:a; check "until another is picked" '"file":"[^"]*lagoon.jpg"' ipc wallpaper status
ipc wallpaper set ""; start Lost z; check "it has to be one of its own" '"error":"[^"]' ipc theme status
