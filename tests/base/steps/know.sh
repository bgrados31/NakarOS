# NEEDS: LIMIT=90
# The tour: Nako shows the desktop, tries what is suggested, saves what is chosen and can be left anytime.
t() { ipc tour status; }
center() { t | sed 's/.*"zone":\[\([0-9,]*\)\].*/\1/' | awk -F, '{print int($1 + $3 / 2), int($2 + $4 / 2)}'; }
upto() { for i in $(seq 60); do t | grep -q "$1" && return; sleep .1; done; }
nakar desktop tour; check "opens with a command" '"step":"hello"' t; sleep 2.6; photo 1-hello
check "and Nako no longer introduces itself on its own" '"met":true' cat "$XDG_STATE_HOME/nakar/mascot.json"
check "its spot on the bar stays free" '"out":false' ipc mascot status
ipc tour next; sleep 2.6; photo 2-nako; ipc tour next; sleep 2.4; photo 3-mode; ipc tour next; sleep 2.4; photo 4-background
ipc tour next; sleep 3; check "highlights the real island" '"zone":\[[0-9]' t; photo 5-house
ipc tour next; check "propone probarlo" '"waiting":true' t; sleep 2.2; photo 6-control
click $(center); upto '"tried":true'; check "the click passes to the highlighted area" '"tried":true' t; check "and opens the panel" '"panel":"control"' ipc panel status; sleep 2; photo 7-tested
ipc tour next; check "continuing closes it" '"panel":""' ipc panel status; ipc tour next; sleep 3; photo 8-start
ipc tour next; upto '"tried":true'; check "if not tried, opens it" '"step":"start","tried":true' t; sleep 1.2; key 33 23; sleep .8; photo 9-writes
check "and you can type in Launcher" '"app"' ipc launcher results
ipc tour next; check "then, the keys" '"step":"keys"' t; ipc tour back; check "can go back" '"step":"start"' t
ipc tour next; ipc tour next; ipc tour next; sleep 2.6; photo 10-end; ipc tour next; upto '"active":false'; check "and ends" '"active":false' t; sleep 1; photo 11-after
nakar desktop tour; sleep 2; key 1; sleep 2.2; check "Escape skips it" '"active":false' t
