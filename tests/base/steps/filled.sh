# A window that fills the screen: the bar takes its color, the dock leaves it the room and comes back at the edge, and everything returns afterwards.
# NEEDS: LIMIT=90
pixel() { python3 -c 'import sys; from PIL import Image; print("%d %d %d" % Image.open(sys.argv[1]).convert("RGB").getpixel((int(sys.argv[2]), int(sys.argv[3]))))' "$OUT/$1.png" "$2" "$3"; }
near() { python3 -c 'import sys; a, b = ([int(v) for v in s.split()] for s in sys.argv[1:]); sys.exit(max(abs(x - y) for x, y in zip(a, b)) > 8)' "$1" "$2"; }
konsole --separate --nofork -e sleep 80 >/dev/null 2>&1 & for i in $(seq 60); do ipc apps dock | grep -q '"windows":1' && break; sleep .1; done; sleep 1
photo before
busctl --user call org.kde.kglobalaccel /component/kwin org.kde.kglobalaccel.Component invokeShortcut s "Window Maximize" >/dev/null; relocate 700 400; sleep 2.6; photo filled
near "$(pixel filled 1000 20)" "$(pixel filled 1000 41)" && ok "the bar continues the window" || ko "the bar continues the window" "$(pixel filled 1000 20) / $(pixel filled 1000 41)"
check "the bar of the desktop carries its title" '"titled":true.*"top":36,"height":824' ipc windows filled
near "$(pixel filled 700 840)" "$(pixel filled 300 700)" && ok "and it reaches the bottom" || ko "and it reaches the bottom" "$(pixel filled 700 840)"
relocate 700 859; sleep .9; photo dock-back
near "$(pixel dock-back 700 820)" "$(pixel filled 700 820)" && ko "the dock comes back at the edge" "" || ok "the dock comes back at the edge"
relocate 700 818; sleep .8; photo dock-over; near "$(pixel dock-over 700 791)" "$(pixel filled 700 791)" && ko "and stays while it is used" "" || ok "and stays while it is used"
relocate 700 300; sleep 1.3; photo dock-gone; near "$(pixel dock-gone 700 820)" "$(pixel filled 700 820)" && ok "and goes" || ko "and goes" "$(pixel dock-gone 700 820)"
click 1300 20; sleep 1; photo control; key 1; sleep .4; click 700 20; sleep 1; photo today; key 1; sleep .4
ipc panel open today; sleep .6; click 700 820; check "a click where the dock was closes what is open" '"panel":""'
ipc orders run volumeUp; sleep .8; photo sound
click 700 400; sleep .3; busctl --user call org.kde.kglobalaccel /component/kwin org.kde.kglobalaccel.Component invokeShortcut s "Window Minimize" >/dev/null; sleep 1.2; photo after
near "$(pixel after 1000 41)" "$(pixel filled 1000 41)" && ko "and everything returns" "" || ok "and everything returns"
# its buttons, in the bar
click 700 860; click 1375 18; sleep .1; busctl --user call org.kde.kglobalaccel /component/kwin org.kde.kglobalaccel.Component invokeShortcut s "Walk Through Windows" >/dev/null; sleep 1
click 200 818; sleep .4; ipc windows toggle 0; check "it comes back" '"titled":true' ipc windows filled; sleep .5; photo again
click 1348 18; check "restores" '^\[\]$' ipc windows filled; sleep .8; photo restored
near "$(pixel restored 700 10)" "0 0 0" && ko "the desktop stays in its place" "" || ok "the desktop stays in its place"
