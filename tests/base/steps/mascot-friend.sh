# What a friend asks the mascot to do, as it arrives from Social.
est() { ipc mascot status; }
wait_for() { for _ in $(seq 80); do [[ $(est | jq -r ".$1") == "$2" ]] && return; sleep .1; done; }
ask() { ipc mascot friend "{\"name\":\"Luis\",\"gesture\":\"$1\"}"; }
check "only what it knows" '^false$' ask explode
check "a hug" '^true$' ask heart; wait_for landed true; sleep .7; photo hug; check "saying who sends it" 'Luis' est; ipc mascot quiet; wait_for busy false
check "a trick" '^true$' ask trick; sleep .6; check "announced" 'Luis' est; sleep 3; photo trick; check "and done" '"busy":true' est; sleep 5; ipc mascot quiet; ipc mascot home; wait_for out false
ipc orders run quiet >/dev/null; sleep .3; check "not while asked for quiet" '^false$' ask greet
