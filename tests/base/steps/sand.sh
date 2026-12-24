# NEEDS: LIMIT=100
# Nako on the desktop: goes down by burying into the bar, travels under the sand, builds castles, sleeps tucked in and returns the way it came.
est() { ipc mascot status; }
en() { est | jq -r ".$1"; }
wait_for() { for _ in $(seq 60); do [[ $(en "$1") == "$2" ]] && return; sleep .1; done; }
sleep .6; ipc mascot ask pasea; sleep .75; photo 1-se-buries; wait_for hosted false; check "comes out through the sand, far from the bar" '"hosted":false' est; sleep .6; photo 2-peeks
wait_for landed true; check "steps on the desktop" '"landed":true' est; wait_for busy false; ipc mascot quiet
X1=$(en x); ipc mascot prank treasure; sleep 1.6; photo 3-travels; wait_for symbol pearl; check "finds something" '"symbol":"pearl"' est; sleep .5; photo 4-pearl; sleep 1.2; photo 5-treasure
[[ $(en x) != "$X1" ]] && echo "  ✔ and it is not where it was buried" || echo "  ✘ it has not moved"
sleep 2.5; ipc mascot quiet; ipc mascot prank castle; sleep 2; photo 6-castle; sleep 2.6; photo 7-celebrates; sleep 1.4; photo 8-se-falls; sleep 2.5
ipc mascot quiet; ipc mascot ask duerme; wait_for asleep true; sleep 2; photo 9-siesta; check "falls asleep" '"asleep":true' est
ipc mascot home; sleep 1; photo 10-se-va; wait_for out false; check "returns to the bar" '"out":false' est; sleep 1.2; photo 11-at-home
