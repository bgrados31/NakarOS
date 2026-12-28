# Real keyboard shortcuts, through KWin.
sleep 1; key 125; check "Meta opens the launcher" open ipc launcher status; key 125; check "and closes it" closed ipc launcher status
key 125+30; check "Meta+A, control" '"panel":"control"'; key 125+49; check "Meta+N, notifications" '"panel":"today"'
key 125+29+47; check "Meta+Ctrl+V, volume mixer" '"panel":"control","page":"sound"'; sleep .6; photo mixer; key 1
key 125+47; check "Meta+V, clipboard" '"panel":"clipboard"'; sleep .6; photo clipboard; key 99; check "Print Screen, choose an area" '"active":true,"mode":"zone"' ipc capture status; key 1; check "and Esc leaves it" '"active":false' ipc capture status
key 125+42+20; check "Meta+Shift+T, copy text" '"active":true,"mode":"text"' ipc capture status; key 1
key 125+42+31; check "Meta+Shift+S, choose an area" '"active":true,"mode":"zone"' ipc capture status; key 1; check "and Esc leaves it" '"active":false' ipc capture status
key 125+42+19; check "Meta+Shift+R, record an area" '"active":true,"mode":"record"' ipc capture status; key 1; check "and Esc leaves it too" '"active":false' ipc capture status
key 29+56+111; check "Ctrl+Alt+Supr, salir" '"panel":"session"'; key 1; check "Esc" '"panel":""'
key 115; check "volume up" '"volume":67'; key 114 114; check "bajarlo" '"volume":57'; sleep .5; photo volume; HOLD=1.3 key 115; check "held down it keeps rising" '"volume":\(7[2-9]\|[89][0-9]\|100\)'; HOLD=2.6 key 114; check "and going down, to the end" '"volume":[0-9],'; key 113; check "silence" '"muted":true'
key 225; check "more brightness" '"brightness":75'; HOLD=1.5 key 224; check "brightness too, held down" '"brightness":\([1-5][0-9]\|[0-9]\),'; key 164; check "pause" '"playing":false'; key 163; check "next" '"media":"Bruma"'
