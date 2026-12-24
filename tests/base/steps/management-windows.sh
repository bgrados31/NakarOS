# Window management (Point 6): tiling with suggestion for the other slot (Snap Assist), PiP and minimize the rest.
konsole --separate --nofork -e sleep 55 >/dev/null 2>&1 &
kwrite >/dev/null 2>&1 &
check "opens two windows" 'kwrite' ipc windows list
sleep .8

# Snap the active window to the left -> opens suggestion for the right
ipc windows arrange left
check "snapping to the left suggests windows for the right" '"side":"right"' ipc windows snapStatus
sleep .5; photo snap-assist

# Escape closes suggestions
key 1; sleep .3
check "Escape closes Snap Assist" '"side":""' ipc windows snapStatus

# Minimize the rest and restore
ipc windows minimizeOthers; sleep .4
check "minimizes the other windows" '"minimized":true' ipc windows list
ipc windows minimizeOthers; sleep .4
no "restores the minimized windows" '"minimized":true' ipc windows list

# Picture-in-picture (PiP)
ipc windows pip; sleep .3
ok "enables Picture-in-picture mode without errors"
