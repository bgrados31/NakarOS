# NEEDS: LIMIT=100
# Fishes, catches a notification, buries what is trashed and lies under the umbrella.
est() { ipc mascot status; }
en() { est | jq -r ".$1"; }
wait_for() { for _ in $(seq 90); do [[ $(en "$1") == "$2" ]] && return; sleep .1; done; }
sleep .6; touch "$HOME/.local/share/Trash/files/foto vieja.png"; wait_for gesture bury; check "buries what is trashed" '"gesture":"bury"' est; sleep 1; photo 1-buries
[[ -f "$HOME/.local/share/Trash/files/foto vieja.png" ]] && ok "without touching the file" || ko "touched the file" ""
wait_for gesture ""; sleep .4; ipc mascot quiet; ipc mascot ask "pesca algo"; wait_for gesture fish; check "fishing" '"gesture":"fish"' est; sleep 3.6; photo 2-throw; wait_for gesture ""; sleep .3; ipc mascot quiet; sleep .3
notify-send -a Firefox -i firefox "Descarga lista" "informe.pdf"; wait_for gesture fish; check "catches the notification" '"gesture":"fish"' est; sleep 5; photo 3-notice; check "and says whose it is" 'Firefox' est; wait_for gesture ""; ipc mascot quiet
ipc mascot ask "vamos a la playa"; wait_for lounging true; check "lies in the sun" '"lounging":true' est; sleep 2; photo 4-beach
ipc mascot home; wait_for out false; check "and goes home" '"out":false' est
