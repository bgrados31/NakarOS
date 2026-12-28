# The control center: opening it, moving the glass sliders, toggles and its pages.
sleep 1.5; click 1290 26; check "the status island opens control" '"panel":"control"'; sleep .8; photo control
click 1100 175; check "tapping the glass slider sets volume" '"volume":2[0-9]'
drag 1100 235 1200 235; check "dragging sets brightness" '"brightness":5[0-9]'
click 1025 175; check "tapping the speaker mutes" '"muted":true'
click 1322 305; check "warm light" '"night":true'; click 1070 385; check "stay awake" '"awake":true'
click 1322 385; check "power switches from one to another" '"profile":"performance"'
click 1196 305; check "do not disturb" '"quiet":true' ipc notices status; click 1196 305; check "and turns off" '"quiet":false' ipc notices status
click 1306 562; check "pauses music" '"playing":false'; click 1346 562; check "next song" '"media":"Bruma"'
click 1070 305; check "dark mode" '"dark":true' ipc mode status; sleep .8; photo dark; click 1070 305; check "light mode" '"dark":false' ipc mode status
key 1; check "Esc closes it" '"panel":""'; ipc orders run lock; check "lock" 'session lock'
ipc panel open control; sleep 1; click 1160 105; sleep .8; check "the wifi page scans networks" '"scan":true'; photo wifi
click 1100 240; sleep .6; for k in 42+4 42+5 30 48 46 32 18 33; do key $k; sleep .15; done; photo password; key 28; check "searching again does not take away the password being typed" 'join Vecinos 5G #$abcdef'
click 1010 43; sleep .5; no "stops scanning on return" '"scan":true'
click 100 500; check "a click outside closes it" '"panel":""'
# What stays running without a window: its name, going to it, and its menu as one more page
sleep 1; click 1290 26; sleep 1; photo background; click 1050 690; check "the one with only a strange name is known, and it is told" 'activate files'; check "and the center closes" '"panel":""'
right 1158 26; check "the right button on the bar shows what it offers" '"page":"app:files_status_icon_1"'; sleep .8; photo offers
click 1100 88; check "one of its choices" 'menu _Mute'; check "closes" '"panel":""'
click 1190 26; check "one with only a menu shows it with any button" '"page":"app:sync"'; sleep .6; click 1010 43; sleep .5; check "and one can go back" '"page":"[^"]*"'; photo back; key 1
relocate 1158 26; sleep .7; photo hover
