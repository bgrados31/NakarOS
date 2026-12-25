# Notifications: pop up, are saved, replied to and silenced.
notifies Firefox firefox "Descarga lista" "informe.pdf" default Abrir ver "Ver en la carpeta"; check "peeks" '"fresh":1,"unseen":1' ipc notices status; sleep .8; photo one
notifies Discord dialog-information "Lucía" "¿Vienes a cenar?"; URG=2 notifies Sistema battery-caution "Batería baja" "Queda un 9 %"; check "are grouped" '"count":3,"fresh":3' ipc notices status; sleep .8; photo three
sleep 8; check "normal ones are saved automatically and urgent ones stay" '"count":3,"fresh":1' ipc notices status
ipc panel open today; sleep 1; photo today; check "once viewed they are no longer pending" '"unseen":0' ipc notices status
key 1; ipc notices quiet true; sleep .4; notifies Otro mail-unread "Correo" "Hola"; check "with do not disturb they do not pop up, but are saved" '"count":4,"fresh":0' ipc notices status
URG=2 notifies Sistema battery-caution "Muy baja" "Queda un 3 %"; check "urgent ones do" '"fresh":1' ipc notices status
ipc notices clear; check "clear all" '"count":0' ipc notices status
# Silence with an end, an app that never pops up, and the list after a restart
ipc notices quiet false; ipc notices quietFor 60; check "silence for an hour has an end" '"quiet":true,"until":[1-9]' ipc notices status
ipc notices quiet false; check "and turning it off forgets it" '"quiet":false,"until":0' ipc notices status
ipc notices silence Firefox true; check "an app can be silenced" '"silent":\["Firefox"\]' ipc notices status
notifies Firefox firefox "Otra descarga" "foto.jpg"; check "what it sends goes to the list without popping up" '"count":1,"fresh":0' ipc notices status
ipc notices silence Firefox false; check "until it is allowed again" '"silent":\[\]' ipc notices status
sleep 1.3; check "the list is kept for after a restart" 'Otra descarga' cat "$XDG_STATE_HOME/nakar/notices-list.json"

# A click on one that says nothing of where to go: the app that sent it; and they wait while the pointer is over them
cat >"$HOME/.local/share/applications/org.test.Radio.desktop" 2>/dev/null <<X || true
[Desktop Entry]
Type=Application
Name=Radio de prueba
Exec=touch $HOME/radio-open
X
ipc notices clear; sleep 1; notifies org.test.Radio '' 'En directo' 'Empieza ahora'; check "it pops up" '"fresh":1' ipc notices status
ID=$(ipc notices status | jq -r '.ids[0] // empty'); ipc notices open "$ID" >/dev/null; check "a click opens the app that sent it" . ls "$HOME/radio-open"; check "and the notice is over" '"count":0' ipc notices status

# Who keeps writing does not pile up on the screen, only in the list
ipc notices clear; notifies Discord '' 'Marta' 'Uno'; notifies Discord '' 'Marta' 'Dos'; notifies Discord '' 'Hugo' 'Tres'; check "the last message of each one pops up, and the list has them all" '"count":3,"fresh":2' ipc notices status
