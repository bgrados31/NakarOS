# NEEDS: LIMIT=80
# Nako's symbols: each thing that happens pops up its own, and the important part of the sentence is bold without showing the markup.
est() { ipc mascot status; }
leaves() { ipc mascot ask "$1"; check "\"$1\" pops up $2" "\"symbol\":\"$2\"" est; [[ -n ${3:-} ]] && { sleep .45; photo "$3"; }; sleep .3; }
sleep .5; ipc mascot call; sleep 1
leaves "te quiero" heart heart; leaves "eres feo" cloud cloud; leaves "help" idea idea; leaves "xyzzy plugh" question doubt; leaves "pon música y baila" "note\|done\|question"
leaves "thanks" heart; leaves "pon el volumen al 30" done done
check "the sentence does not show markup" '"says":"[^*]*"' est
ipc mascot ask "quita todas las alarmas"; check "asking pops up a question mark" '"symbol":"question"' est; ipc mascot press no; sleep .4
for i in 1 2 3 4; do click 560 86; done; check "getting angry, its vein" '"symbol":"anger"' est; sleep .3; photo anger; for i in 1 2 3; do click 560 86; done
check "marearse, estrellas" '"symbol":"stars"' est; sleep .7; photo dizzy; sleep 4.4; check "and gets over it" '"mood":"normal"' est
key 1; sleep 1; ipc mascot moment lowBattery 15; check "the battery, rush" '"symbol":"drop"' est; sleep .8; photo battery
