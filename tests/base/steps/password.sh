# The window that asks for the password when something needs permission
# NEEDS: LIMIT=90
ipc keeper ask "Authentication is required to install software" ana; sleep .9; photo password
control type nope 2>/dev/null || { for k in 49 24 25 18; do key $k; done; }
key 28; sleep .25; photo password-checks
check "a wrong one is said" wrong ipc keeper last; sleep .6; photo password-wrong
for k in 25 18 30 19 38; do key $k; done; key 28; check "the right one opens" accepted ipc keeper last; sleep .15; photo password-opens; sleep .8; photo password-after
ipc keeper ask "Authentication is needed to run a program as the super user" root; sleep .8; key 58; key 30; sleep .2; photo password-root; key 58
key Escape 2>/dev/null; key 1; check "Escape cancels it" cancelled ipc keeper last
# While it is there, nothing else takes the keyboard
ipc panel open control; ipc keeper ask "Something" ana; check "the panel closes" '"panel":""'
key 1
# With a finger that the computer knows, it is asked for first
ipc keeper teach true
ipc keeper ask "Authentication is required to install software" ana; sleep 1; photo finger
ipc keeper finger false; sleep .4; photo finger-unknown; ipc keeper finger true; check "a known one opens" accepted ipc keeper last; sleep .8
ipc keeper ask "Something" ana; sleep .8; key 25; check "whoever writes goes to the password" stopped ipc keeper last; sleep .4; for k in 18 30 19 38; do key $k; done; sleep .3; photo finger-writes; key 28; check "without losing a letter" accepted ipc keeper last; sleep .8
ipc keeper ask "Something" ana; sleep .8; key 1; check "Escape cancels it" cancelled ipc keeper last
# After a wrong one it waits for a finger again: the right one is not sent until it is asked for
ipc keeper ask "Something" ana; sleep .8; for k in 49 24 25 18; do key $k; done; key 28; check "a wrong one, with a finger known" wrong ipc keeper last; sleep .6
for k in 25 18 30 19 38; do key $k; done; key 28; check "and then the right one opens" accepted ipc keeper last; sleep .8
