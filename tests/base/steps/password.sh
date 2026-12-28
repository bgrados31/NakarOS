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
# With a finger that the computer knows
cat >"$HOME/bin/with-finger" <<X
#!/bin/sh
case "\$1 \$2 \$3" in "settings account finger") echo '{"ok":true,"ready":true}';; *) exec "$(command -v nakar)" "\$@";; esac
X
chmod +x "$HOME/bin/with-finger"
ipc keeper bin "$HOME/bin/with-finger"
ipc keeper ask "Authentication is required to install software" ana; sleep 1; photo finger
key 28; check "Enter with nothing written asks for the finger" reading ipc keeper last; sleep .3; photo finger-reads
ipc keeper finger false; sleep .4; photo finger-unknown; key 28; check "again" reading ipc keeper last; ipc keeper finger true; check "a known one opens" accepted ipc keeper last
ipc keeper ask "Authentication is needed to run a program as the super user" root; sleep 1; photo finger-of-another; key 28; sleep .3; check "for somebody else's password it is not offered" asked ipc keeper last; key 1
