# NEEDS: LIMIT=100
# Nako's company: focus for a while, what it remembers, what happened while away and what was copied earlier.
est() { ipc mascot status; }
sleep 6.5; ipc mascot quiet; sleep .5
ipc mascot ask "vamos a estudiar 25 minutos"; check "\"let's study 25 minutes\"" '"focus":true' est; check "and starts reading" '"book","glasses_read"' est; check "notifications wait" '"quiet":true' ipc notices status; sleep 1.4; photo starts
notifies Correo mail "Hola" "Luego te leo"; sleep .4; no "do not interrupt" 'Luego te leo' sh -c 'quickshell ipc --pid '$Q' call notices status | grep -o "\"fresh\":\[[^]]*\]"'
ipc mascot quiet; ipc mascot home; sleep 5; photo reading; ipc mascot ask "cuánto queda"; check "says how much is left" 'Quedan 2[45] minutos' est
ipc mascot hurry; check "when done, notifies and suggests a break" '"buttons":\["rest","other","end"\]' est; check "with what arrived meanwhile" 'llegó un aviso' est; sleep 1; photo finishes
ipc mascot press rest; check "descansa" '"resting":true' est; check "and notifications return" '"quiet":false' ipc notices status
ipc mascot hurry; check "and when the break ends, another round" '"buttons":\["other","end"\]' est; ipc mascot press end; sleep 1
ipc mascot ask "recuerda que la contraseña del wifi es 4821"; check "does not store passwords" 'No guardo contraseñas' est
ipc mascot ask "recuerda que la llave del trastero está en el cajón azul"; check "notes down what it is told" 'Me lo guardo' est; check "for real" 'cajón azul' nakar memories list
ipc mascot ask "dónde está la llave del trastero"; check "and tells it when asked" 'cajón azul' est; sleep .5; photo remembers
ipc mascot ask "olvida lo de la llave"; check "asks before forgetting" '"buttons":\["yes"' est; ipc mascot press yes; no "and forgets it" 'cajón' nakar memories list
ipc mascot quiet; sleep .4; ipc mascot returned 5400000; check "on return, recounts what happened" 'un aviso de' est; sleep .8; photo turn
ipc mascot quiet; sleep .3; ipc mascot ask "qué copié antes"; check "what was copied earlier" '"panel":"clipboard"'
