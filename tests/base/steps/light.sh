# NEEDS: LEVEL=light
# Everything opens without complaints and can be viewed in the screenshots.
notifies Discord dialog-information "Lucía" "¿Vienes a cenar?"; sleep .6; photo rest
for p in control today clipboard capture session background window; do panel $p; photo $p; done; ipc panel open window
ipc launcher toggle; sleep 1; photo start; ipc launcher type fi; sleep .8; photo search; check "the launcher finds" '"app"' ipc launcher results
check "apps notice the level" "light" cat "$HOME/.local/state/nakar/level-now"
