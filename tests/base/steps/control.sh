# The control center: opening it, moving the glass sliders, toggles and its pages.
sleep 1.5; click 1290 26; check "the status island opens control" '"panel":"control"'; sleep .8; photo control
click 1100 175; check "tapping the glass slider sets volume" '"volume":2[0-9]'
drag 1100 235 1200 235; check "dragging sets brightness" '"brightness":5[0-9]'
click 1025 175; check "tapping the speaker mutes" '"muted":true'
click 1232 300; check "warm light" '"night":true'; click 1324 300; check "stay awake" '"awake":true'
click 1140 385; check "power switches from one to another" '"profile":"performance"'
click 1140 300; check "do not disturb" '"quiet":true' ipc notices status; click 1140 300; check "and turns off" '"quiet":false' ipc notices status
click 1302 482; check "pauses music" '"playing":false'; click 1342 480; check "next song" '"media":"Bruma"'
click 1048 300; check "dark mode" '"dark":true' ipc mode status; sleep .8; photo dark; click 1048 300; check "light mode" '"dark":false' ipc mode status
key 1; check "Esc closes it" '"panel":""'; ipc orders run lock; check "lock" 'session lock'
ipc panel open control; sleep 1; click 1160 105; sleep .8; check "the wifi page scans networks" '"scan":true'; photo wifi
click 1100 240; sleep .6; for k in 42+4 42+5 30 48 46 32 18 33; do key $k; sleep .15; done; photo password; key 28; check "searching again does not take away the password being typed" 'join Vecinos 5G #$abcdef'
click 1010 43; sleep .5; no "stops scanning on return" '"scan":true'
click 100 500; check "a click outside closes it" '"panel":""'
