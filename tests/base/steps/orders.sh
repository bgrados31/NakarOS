# Asking with words: reminders, computer, windows, and what is confirmed before doing it.
R=$HOME/.config/nakar/clock.json
di() { ipc orders ask "$1"; }
res() { ipc orders answer; }
asks() { di "$2"; check "$1" "$3" res; }          # WHAT PHRASE ANSWER
ap() { ipc alarms status; }

asks "count" "cuánto es 15 por 8" '"text":"120"'
asks "volume" "pon el volumen al 40" 'Volumen al 40 %'
asks "silence" "silencio total" 'Silenciado'
asks "modo oscuro" "activa el modo oscuro" 'Modo oscuro activado'; check "for real" '"dark":true' ipc mode status
asks "and of course" "quita el modo oscuro" 'Modo claro activado'; check "also for real" '"dark":false' ipc mode status
asks "do not disturb for a while" "no me molestes por una hora" 'durante 1 h'; check "worn" '"quiet":true' ipc notices status
di "quita el no molestar"; check "removed" '"quiet":false' ipc notices status

asks "reminder" "Oye Nako, recuérdame en 3 segundos sacar la ropa" 'Te lo recuerdo en 3 s'
check "saved with Clock's" 'Sacar la ropa' cat "$R"
check "appears on time" 'Sacar la ropa' ipc notices status; sleep .6; photo reminder
check "and is no longer pending" '"reminders": \[\]' cat "$R"
ID=$(ipc notices status | grep -o 'reminder-[a-z0-9]*' | head -1); ipc notices press "$ID" later; check "in 10 minutes, again" '"later":1' ap
asks "without a time, asks for it" "recuérdame comprar pan" 'Cuándo te lo recuerdo'
asks "and with the answer notes it down" "mañana a las 8" 'mañana a las 8'; check "complete" 'Comprar pan' cat "$R"
asks "lists them" "qué recordatorios tengo" 'Comprar pan, mañana'
asks "alarm" "pon una alarma a las 7 de la mañana de lunes a viernes" '07:00, de lunes a viernes'; no "the alarm is set" '"next":0' ap
asks "deleting is confirmed" "quita todas las alarmas" '"confirms":true'; no "still there" '"next":0' ap
asks "and with yes it is done" "sí" '"do":"yes"'; check "removed" '"next":0' ap
asks "saying no leaves it" "borra los recordatorios" '"confirms":true'; di "no"; check "leaves it" 'lo dejo' res; check "still there" 'Comprar pan' cat "$R"

asks "note" "anota que hay que comprar café" 'Apuntado'; check "in the Note widget" 'hay que comprar café' cat "$HOME/.local/state/nakar/notes.json"
di "anota llamar a Ana"; check "the second goes after" 'café\\nllamar a Ana' cat "$HOME/.local/state/nakar/notes.json"
asks "what it does not know, says so" "explícame la relatividad" '"nothing":true'
asks "not found" "abre zzxxqq" 'No encuentro'
di "busca contrato"; check "searches in Launcher" 'open' ipc launcher status; key 1
di "abre el portapapeles"; check "opens a panel" 'clipboard' ipc panel status; key 1; sleep .3
asks "shutting down is confirmed on screen" "apaga el computador" 'Confírmalo'; check "with its panel" 'session' ipc panel status; key 1
