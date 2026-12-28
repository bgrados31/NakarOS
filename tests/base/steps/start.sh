# The launcher: search, open, pin and computer commands.
case $LANG in en*) count="15% of 240" open="Open" printer=printer turnoff="shut" mode=mode Apagar="Shut down";; *) count="15 % de 240" open="Abrir" printer=impresora turnoff=apag mode=modo Apagar="Apagar";; esac
printf x >"$HOME/Documentos/Presupuesto cocina.xlsx"; printf x >"$HOME/Documentos/list.txt"
click 573 818; check "the button opens the launcher" open ipc launcher status; sleep 1; photo start
key 15; sleep .6; photo all; key 15
key 25 19 18 31 22 25; check "finds files when typing" 'Presupuesto cocina.xlsx' ipc launcher results
ipc launcher type konsole; check "and apps" '"app","Terminal"' ipc launcher results
ipc launcher type konsoel; ipc launcher type frefox; check "even if a letter is missing" '"app","Firefox"' ipc launcher results
ipc launcher type "$count"; check "hace cuentas" '"calc","36"' ipc launcher results
ipc launcher type "nakar.example"; check "recognizes an address" "\"web\",\"$open nakar.example\"" ipc launcher results
ipc launcher type $printer; check "settings by their name" '"setting","' ipc launcher results; sleep .5; photo setting
ipc launcher type $turnoff; check "finds shut down" "\[\[\"order\",\"$Apagar\"\]" ipc launcher results
sleep .4; key 28; check "and asks with a countdown" '"panel":"session"'; sleep 1.5; photo turnoff; no "without shutting down yet" 'session shutdown'
key 1; check "Esc cancels it" '"panel":""'; sleep 8; no "and does not shut down later" 'session shutdown'
ipc launcher toggle; sleep .8; ipc launcher type $mode; sleep .4; key 28; check "switches mode" '"dark":true' ipc mode status; check "and closes" closed ipc launcher status
ipc launcher toggle; sleep .6; ipc launcher type kwrite; sleep .5; right 500 285; sleep .5; photo menu; key 108 108 28; check "pins from the menu" '"id":"org.kde.kwrite","name":"KWrite","pinned":true' ipc apps dock
key 1; check "Esc closes the launcher" closed ipc launcher status
