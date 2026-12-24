# The window bar: grouping, switching windows, the menu, reordering and arranging.
# KWrite, the first one: the later click tests bringing it from behind
kwrite >/dev/null 2>&1 & for i in $(seq 60); do ipc apps dock | grep -q kwrite && break; sleep .1; done; sleep .5
konsole --separate --nofork -e sleep 50 >/dev/null 2>&1 & konsole --separate --nofork -e sleep 50 >/dev/null 2>&1 &
check "groups windows by app" '"id":"org.kde.konsole","name":"Konsole","pinned":true,"windows":2' ipc apps dock
check "and adds unpinned ones" '"id":"org.kde.kwrite","name":"KWrite","pinned":false,"windows":1' ipc apps dock; sleep .8
relocate 798 818; sleep 1.5; photo windows; click 850 818; check "a click brings it to the front" '"id":"org.kde.kwrite"[^}]*"active":true' ipc apps dock
click 850 818; no "another minimizes it" '"id":"org.kde.kwrite"[^}]*"active":true' ipc apps dock
right 850 818; sleep .7; photo menu; key 108 108 28; check "the menu pins it" '"id":"org.kde.kwrite","name":"KWrite","pinned":true' ipc apps dock
drag 700 818 560 818; check "reorders by dragging" '^\[{"id":"firefox"' ipc apps dock; ls "$HOME/.config/nakar/pinned.json" >/dev/null && ok "and saves"
click 798 818; sleep .5; click 100 26; check "the window island opens" '"panel":"window"'; sleep .8; photo settle
click 65 85; sleep .6; click 700 300; check "closes" '"panel":""'
right 798 818; sleep .6; key 103 28; check "closes all of one app" '"id":"org.kde.konsole","name":"Konsole","pinned":true,"windows":0' ipc apps dock
