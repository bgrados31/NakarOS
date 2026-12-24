# NEEDS: LIMIT=100
# Nako's body: speaks from the bar, walks onto the desktop, can be picked up and dropped, and steps aside when there is a window or something fullscreen.
est() { ipc mascot status; }
en() { est | jq -r ".$1"; }
check "has a home on the bar" '"nest":true' est; sleep .8; photo house
ipc mascot call; check "comes without leaving the bar" '"hosted":true,"landed":true' est; check "with space to write to it" '"field":true' est; sleep .5
# volume 40, with the real keyboard
key 47 24 38 22 50 18 49 57 5 11 28; check "you can write to it" 'Volumen al 40' est; photo speech
for i in 1 2 3 4; do click 560 86; done; check "if poked a lot, gets angry" '"mood":"angry"' est; for i in 1 2 3; do click 560 86; done; check "and dizzy" '"mood":"dizzy"' est; sleep .5; photo dizzy; check "and gets over it" '"mood":"normal"' est
key 1; check "Escape quiets it" '"field":false' est; check "and returns to its corner" '"out":false' est
ipc mascot call; sleep .6; ipc panel open today; check "if a panel opens in its spot, steps aside" '"out":false' est; key 1; sleep .5
ipc mascot call; sleep .9; drag 560 86 560 300; check "pulling it out moves it to the desktop" '"hosted":false,"landed":true' est; sleep .4; photo outside
X=$(en x); drag $X 740 300 300; sleep .15; check "lets itself be carried and drops where released" '"x":3[0-9][0-9]' est; check "and lands" '"landed":true,"x":3' est
ipc mascot ask hola; check "and also talks there" '"says":"[^"]' est; sleep .8; photo balloon; key 1; sleep .3
right $(en x) 740; check "right click, its menu" '"speak","focus","letter","nook","play","house","settings"' est; sleep .7; photo menu
relocate 700 300; ipc mascot press house; sleep 5; check "says goodbye and goes home" '"out":false' est; sleep .5
ipc mascot moment loose ""; check "says something on its own from the bar" '"out":true.*"hosted":true' est; sleep 5; check "and quiets down" '"out":false' est
kwrite >/dev/null 2>&1 & V=$!; check "a window opens" kwrite ipc windows list
ipc mascot ask pasea; sleep 1.5; ipc windows arrange max; check "the window covers the floor" '"clear":false' est; kill $V
# With no spot on the bar, walks in and out; and if it was leaving and is called, stays
ipc mascot home; sleep 3; ipc theme reset; sleep .6; ipc mascot call; sleep 1; check "without a home it also comes" '"nest":false' est
ipc mascot home; sleep 1; ipc mascot call; sleep 2; check "if it was leaving, comes back" '"out":true' est; check "and is visible" '"x":[1-9]' est
