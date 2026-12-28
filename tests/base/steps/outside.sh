# NEEDS: SIZE=1600x1200
# Clicking somewhere else closes what is open, also far from the bar, where its window does not reach
mkdir -p "$HOME/.config/nakar"; echo '{"dock":{"yields":false}}' >"$HOME/.config/nakar/desktop.json"      # the dock stays, to press on it
est() { ipc mascot status; }
sleep 2; konsole --separate --nofork -e sleep 80 >/dev/null 2>&1 & check "a window underneath" '"windows":1' ipc apps dock; ipc windows arrange max; sleep 1
for p in today control clipboard; do ipc panel open $p; check "opens $p" "\"panel\":\"$p\""; sleep .5; click 300 1000; check "a click far away closes $p" '"panel":""'; done
ipc panel open today; sleep .5; click 300 500; check "one nearby too" '"panel":""'
ipc panel open today; sleep .5; click 760 1158; check "and one on the dock" '"panel":""'
sleep 2; ipc panel open today; sleep .5; key 42; key 29; HOLD=.4 key 42; sleep .2; check "Shift and Ctrl leave it open" '"panel":"today"'; key 1; check "and Escape closes it" '"panel":""'
right 760 1158; sleep .6; key 42; sleep .3; photo menu; click 300 300; sleep .4; photo menu-gone
# Nako: the conversation ends when one goes on with something else, and that click is not lost
click 720 26; check "it asks what we want" '"field":true' est; sleep 1.2; photo talks; key 42; key 30; sleep .3; check "Shift does not send it away" '"field":true' est
click 300 1000; check "a click on a window ends the conversation" '"field":false' est
ipc mascot call; check "again" '"field":true' est; sleep 1; click 760 1158; check "a click on the dock too" '"field":false' est
ipc mascot call; sleep 1.2; click 1500 26; check "and one on another island" '"field":false' est; check "which opens" '"panel":"control"'; key 1; sleep .5
ipc windows arrange left; sleep .8; ipc mascot call; check "again" '"field":true' est; sleep 1; click 1300 900; check "one on the wallpaper too" '"field":false' est
# Out on the desktop, with its balloon
ipc mascot call; sleep 1; drag 660 86 660 400; check "outside the bar" '"hosted":false,"landed":true' est; sleep 1.5; check "it asks there too" '"field":true' est; sleep 1; photo balloon
click 1300 700; check "a click on the wallpaper closes its balloon" '"field":false' est; ipc mascot call; check "again" '"field":true' est; sleep 1; click 300 600; check "and one on a window" '"field":false' est
