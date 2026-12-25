# Window switching (Alt+Tab), live thumbnails in the dock and overview with virtual desktops (Meta+Tab).
konsole --separate --nofork -e sleep 55 >/dev/null 2>&1 &
konsole --separate --nofork -e sleep 55 >/dev/null 2>&1 &
kwrite >/dev/null 2>&1 &
check "opens three windows" '"id":"org.kde.kwrite"[^}]*"windows":1' ipc apps dock
check "and two of Konsole" '"id":"org.kde.konsole"[^}]*"windows":2' ipc apps dock
sleep .8

# ── live thumbnails when hovering the dock ──
relocate 798 818; sleep 1.4
check "generates window thumbnails with ScreenShot2" '\.png' ipc windows thumbs
photo dock-thumbnail
relocate 100 100; sleep .4

# ── cambiador Alt+Tab ──
ipc switcher next
check "opens the switcher" '"open":true' ipc switcher status
sleep 1.0; photo changer-tide
key 106; sleep .2
check "advances with the right arrow" '"index":2' ipc switcher status
key 28; sleep .5
check "Enter closes the switcher" '"open":false' ipc switcher status

# ── overview (Meta+Tab) and virtual desktops ──
key 125+15
check "Meta+Tab opens the overview" '"open":true' ipc overview status
check "the first desktop counts the three windows" '"count":3' ipc desktops list
sleep .8; photo preview-general-tide

ipc desktops create "Trabajo"
check "creates a second virtual desktop" '"name":"Trabajo"' ipc desktops list
sleep .5
D2=$(ipc desktops list | jq -r '.[] | select(.name=="Trabajo") | .id')
# Going to another desktop, KWin gives the keyboard to its window: the overview has to have it again
D1=$(ipc desktops list | jq -r '.[] | select(.current) | .id')
ipc desktops change "$D2" >/dev/null; sleep .6; ipc desktops change "$D1" >/dev/null; sleep .8; key 1; sleep .3
check "Esc still closes it after changing desktops" '"open":false' ipc overview status; key 125+15; sleep .8
ipc desktops rename "$D2" "Proyectos"
check "renames the virtual desktop" '"name":"Proyectos"' ipc desktops list
sleep .5

# Drag the first window card centered onto the second desktop pill above
drag 320 310 740 46
sleep .6
check "drag moves the window to the second desktop" '"name":"Proyectos","position":1,"current":false,"count":1' ipc desktops list
photo preview-general-desktops

# Search by typing in the overview (filters across all desktops)
key 37 17 19 23 20 18; sleep .5
photo preview-general-search
key 28; sleep .5
check "Enter activates the searched window and closes the overview" '"open":false' ipc overview status
win_active() { ipc windows list | jq -r '.[] | select(.active==true) | .app'; }
check "KWrite becomes active" 'org.kde.kwrite' win_active

# Clean up the second desktop and check the neutral views
ipc desktops remove "$D2"
no "removes the second desktop" '"name":"Proyectos"' ipc desktops list

ipc theme reset; sleep .6
ipc switcher next; sleep .8
check "neutral switcher loads without errors" '"open":true' ipc switcher status
photo changer-neutral
key 1; sleep .3
ipc overview open; sleep .8
check "neutral overview loads without errors" '"open":true' ipc overview status
photo preview-general-neutral
key 1; sleep .3
check "neutral appearance stays clean" '"fallen":\[\]' ipc theme status
