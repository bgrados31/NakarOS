# Real keyboard shortcuts, through KWin.
sleep 1; key 125; check "Meta opens the launcher" open ipc launcher status; key 125; check "and closes it" closed ipc launcher status
key 125+30; check "Meta+A, control" '"panel":"control"'; key 125+49; check "Meta+N, notifications" '"panel":"today"'
key 125+47; check "Meta+V, clipboard" '"panel":"clipboard"'; sleep .6; photo clipboard; key 99; check "Impr Pant, capturar" '"panel":"capture"'
key 29+56+111; check "Ctrl+Alt+Supr, salir" '"panel":"session"'; key 1; check "Esc" '"panel":""'
key 115; check "volume up" '"volume":67'; key 114 114; check "bajarlo" '"volume":57'; sleep .5; photo volume; key 113; check "silence" '"muted":true'
key 225; check "more brightness" '"brightness":75'; key 164; check "pause" '"playing":false'; key 163; check "next" '"media":"Bruma"'
