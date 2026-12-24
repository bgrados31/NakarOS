# NEEDS: MODE=dark
# Everything opens without complaints and can be viewed in the screenshots.
notifies Discord dialog-information "Lucía" "¿Vienes a cenar?"; sleep .6; photo rest
for p in control today clipboard capture session background window; do panel $p; photo $p; done; ipc panel open window
ipc launcher toggle; sleep 1; photo start; ipc launcher type fi; sleep .8; photo search; check "the launcher finds" '"app"' ipc launcher results
# The hours of dark mode, written by hand in the Display page of control
ipc mode set auto; ipc panel open control; sleep 1; click 1346 234; sleep 1
click 1129 292; key 29+30 3 3 2 6 28; check "the hour it gets dark, by hand" '"from":"22:15"' ipc mode status
