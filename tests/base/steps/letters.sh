# NEEDS: LIMIT=110
# Letters in a bottle: written, arrive when due, read and saved. And Nako's beach and display case.
est() { ipc mascot status; }
closes() { key 1; no "closes with Escape" '"open":true'; sleep .4; }
sleep 6.5; ipc mascot quiet; sleep .5
ipc mascot ask "escribe una carta a mi yo del futuro"; check "\"a letter to my future self\" opens the paper" '"panel":"letter"'; sleep 1.2; key 35 24 38 30; sleep .4; photo write
closes; ipc panel open letter; sleep 1; photo returns; key 29+28; no "Control + Enter throws it into the sea" '"open":true'
check "and says goodbye to it" 'Al agua' est; sleep 1; photo launches; check "keeps it until its day" '"opens":[1-9]' sh -c 'nakar bottle list'
sleep 3; ipc mascot quiet; ipc mascot send '{"to":"me","text":"Querida yo: acuérdate de regar la albahaca.\n\nY de llamar a la abuela, que se ríe mucho cuando le cuentas lo del cangrejo.","paper":"sea"}'
sleep 7; check "the one that is due, the sea brings back" 'Ha llegado una botella' est; sleep .6; photo arrives
ipc mascot press read; check "read on its paper" '"panel":"letter"'; sleep 1.2; photo read; no "and no longer carries the bottle" '"wear":\["bottle' est
closes; ipc panel open letter; sleep .8; click 575 45; sleep .8; photo list; closes
for t in seashell conch star boot coral pearl seahorse coin; do ipc mascot found $t >/dev/null; done; check "keeps what it finds" '"treasures":8' est
ipc panel open nook; sleep 1.2; drag 520 470 800 330; sleep .5; click 440 470; sleep 1.6; photo beach; check "what is dragged stays on the sand" '"id":"[a-z]*","x":0.[67]' cat "$XDG_STATE_HOME/nakar/treasures.json"
closes; ipc mascot ask "enséñame tu colección"; check "the display case can also be asked for by voice" '"panel":"nook"'; sleep 1; click 480 130; sleep .5; photo showcase
closes; nakar bottle send <<<'{"to":"file","text":"Para quien la encuentre: hoy ha hecho sol.","paper":"coral","signature":"Ana"}' >/dev/null; B=$(ls "$HOME"/*/*.bottle "$HOME"/*.bottle 2>/dev/null | head -1)
nakar desktop letter "$B"; check "a .bottle file opens with double click" '"panel":"letter"'; sleep 1; photo file
closes; W=$XDG_CONFIG_HOME/nakar/widgets.json; nakar desktop widgets put tide nakar:Beach '{"x":"left","y":"top"}' >/dev/null; check "and its beach is also a widget" 'nakar:Beach","up":true\|"up":true' ipc widgets status; sleep 1.5; photo widget
