# NEEDS: LIMIT=100
# The wave crosses the desktop with Nako on top, and Nako peeks out from behind a window.
est() { ipc mascot status; }
en() { est | jq -r ".$1"; }
wait_for() { for _ in $(seq 90); do [[ $(en "$1") == "$2" ]] && return; sleep .1; done; }
sleep .6; ipc mascot ask "haz una ola"; wait_for wave true; check "the wave comes" '"wave":true' est; X1=$(en x)
wait_for surfing true; check "lifts it" '"surfing":true' est; sleep .3; photo 1-surfs; (($(en h) > 40)) && ok "and rides above the floor" || ko "walks on the floor" "$(en h)"
wait_for gesture soaked; check "comes out soaked" '"gesture":"soaked"' est; photo 2-soaked; X2=$(en x); ((X2 - X1 > 250 || X1 - X2 > 250)) && ok "at the other end" || ko "did not carry it" "$X1 → $X2"
wait_for wave false; check "the wave retreats" '"wave":false' est; wait_for busy false; ipc mascot quiet
kwrite >/dev/null 2>&1 & for i in $(seq 60); do ipc apps dock | grep -q kwrite && break; sleep .1; done; sleep 1
ipc mascot prank spy; wait_for spying true; check "peeks out from behind the window" '"spying":true' est; sleep 1.2; photo 3-spies
wait_for spying false; wait_for landed true; check "and returns to the floor" '"landed":true' est; wait_for busy false
ipc mascot prank spy; wait_for spying true; sleep .8; pkill kwrite; sleep 1; check "if they close it, ducks" '"spying":false' est
