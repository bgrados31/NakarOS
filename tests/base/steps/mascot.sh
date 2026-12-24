# NEEDS: LIMIT=100
# Nako: introduces itself, understands, asks, notifies about what is playing, plays, can be picked up, and leaves when in the way.
est() { ipc mascot status; }
sleep 6.5
check "comes down to introduce itself" '"out":true' est; photo low; sleep 3.4
check "and says hello" 'Soy Nako' est; check "only once" '"met":true' cat "$XDG_STATE_HOME/nakar/mascot.json"
nakar nako "pon el volumen al 40"; check "obeys from the command line" 'Volumen al 40 %' est; check "for real" '"field":true' est; photo speech
ipc mascot ask "quita todas las alarmas"; check "deleting is confirmed with buttons" '"buttons":\["yes","no"\]' est; sleep .8; photo confirms
ipc mascot press no; check "and you can say no" 'lo dejo' est
ipc mascot ask "ponte las gafas"; check "puts things on" 'sun_glasses' est
ipc mascot ask "cambia de color"; check "changes color" '"color":"coral"' est; sleep .7; photo dressed
ipc mascot ask "vamos a jugar"; check "ofrece juegos" '"ppt","number","hideout"' est
ipc mascot press number; check "thinks of a number" '"game":"number"' est; ipc mascot ask 0; check "da pistas" 'Más alto\|Sube' est
ipc mascot ask "qué hora es"; check "and drops the game if asked something else" 'Son las' est
ipc mascot ask "recuérdame en 2 segundos regar"; sleep 2.6; check "reminds in person" 'recordara: Regar' est; sleep .6; photo remembers
ipc mascot press done; check "and the button removes the notification" '"ids":\[\]' ipc notices status
