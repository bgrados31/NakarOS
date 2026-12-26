T=$HOME/.local/share/nakar/themes/probe; mkdir -p "$(dirname $T)"; cp -r "$NAKAR_DATA/themes/tide" $T
sets() { jq "$1" $T/theme.json >$T/t && cp $T/t $T/theme.json; ipc theme set $T; }
sets 'del(.moments)|.mascot={look:"pixel",color:"mint",phrases:{call:["En guardia"]}}'; sleep .5; ipc mascot call; check "the theme gives it phrases, color and style" '"look":"pixel","color":"mint".*En guardia' ipc mascot status; sleep .8; photo pixel
sets '.mascot.color="#3366cc"'; check "and a color of its own" '"color":"#3366cc"' ipc mascot status
sets '.mascot.color="azulón"'; check "an invalid color is rejected" 'Mascota no válida' ipc theme status
