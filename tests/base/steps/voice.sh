# NEEDS: VOICE=1 LIMIT=100
# Nako's voice: without an ear it offers to download it; with one, it hears, does, answers out loud and listens again if it asked.
est() { ipc mascot status; }; request() { cat "$HOME/orders" 2>/dev/null; }
V="$XDG_DATA_HOME/nakar/voice"; C="$XDG_CONFIG_HOME/nakar/mascot.json"
sleep 7.5; ipc mascot home; sleep 1.5
nakar desktop listen; sleep 1.6; check "without an ear, explains what is missing" '154 MB' est; check "and lets you decide" '"buttons":\["yes","no"\]' est; photo missing
ipc mascot press no; sleep .4; check "if not, does not insist" '"says":""' est
mkdir -p "$V/ear" "$V/es-light/espeak-ng-data"; touch "$V"/ear/{encoder.int8.onnx,decoder.int8.onnx,tokens.txt,silero_vad.int8.onnx} "$V"/es-light/{voice.onnx,tokens.txt}
ipc mascot refresh; sleep .8; check "notices it already has it" '"ear":true,"voice":true' est
# By default does not read aloud: sounds while typing, and if it asks it listens again
printf '%s\n' "quita todas las alarmas" "no" >"$HOME/said"; ipc alarms add '{"at": 4102444800000, "name": "Ir", "kind": "alarm"}' >/dev/null 2>&1
nakar desktop listen; check "pregunta escribiendo" '"buttons":\["yes","no"\]' est; check "suena mientras escribe" '"chirp":"[^"]*alarm' est; check "and then listens to the answer" '"listening":true' est; sleep 2.2; no "without reading aloud" '"say"' request
ipc mascot home; echo '{"voice":{"talk":"voice"}}' >"$C"; sleep 1.5
printf '%s\n' "Naco, pon el volumen al 40." "quita todas las alarmas" "sí" >"$HOME/said"
nakar desktop listen; sleep .75; check "listens" '"listening":true' est; photo listens
check "moves its mouth when answering" '"speaking":true,"mouth":90' est; check "does what it heard" 'Volumen al 40 %' est; photo answers; check "tells the ear its name" '"name":"Nako"' request; check "and answers out loud" '"say":"Volumen al 40 %"' request
 check "then goes quiet" '"speaking":false,"mouth":0' est
ipc alarms add '{"at": 4102444800000, "name": "Ir", "kind": "alarm"}' >/dev/null 2>&1; nakar desktop listen; check "if it asks" '"buttons":\["yes","no"\]' est; check "starts listening again on its own" '"listening":true' est
sleep 2; check "and understands yes" '"buttons":\[\]' est; sleep 1.2
nakar desktop listen; sleep 2; check "if it hears nothing, says so in its own words" 'No te oí\|olas\|sonido' est
sleep 1.5; ipc mascot ask "qué hora es"; sleep .5; check "typing after speaking stays out loud" 'Son las' request
ipc mascot home; sleep 2; n=$(request | grep -c '"say"'); ipc mascot ask "qué hora es"; sleep .8; check "if only typed to, does not speak" "^$n\$" grep -c '"say"' "$HOME/orders"
echo '{"voice":{"talk":"always","wake":true,"pitch":1.1}}' >"$C"; sleep .8; check "waits to hear its name if turned on" '"attentive":true' request
ipc mascot ask "qué hora es"; sleep .6; check "with \"always\" speaks, with the chosen tone" '"tone":1.1' request
echo '{"voice":{"talk":"never","wake":false}}' >"$C"; sleep .8; check "and turns off" '"attentive":false' request
