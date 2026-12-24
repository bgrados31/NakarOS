# NEEDS: SIZE=800x600 MODE=dark LEVEL=light LIMIT=70
# The tour on a small screen, in dark mode and without animations: everything fits and nothing waits.
t() { ipc tour status; }
ipc tour start; sleep .8; photo 1-hello
for p in nako mode background house control; do ipc tour next; sleep .7; photo 2-$p; done
ipc tour next; sleep .8; check "opens it" '"tried":true' t; photo 3-control
ipc tour next; sleep .7; photo 4-dock; ipc tour next; sleep .7; photo 5-start; ipc tour next; sleep 1; photo 6-open; ipc tour next; sleep .7; photo 7-keys; ipc tour next; sleep .7; photo 8-end
ipc tour next; sleep .8; check "and ends" '"active":false' t
