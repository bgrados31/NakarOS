# NEEDS: LIMIT=100
# NEEDS: BEFORE=0.1.0
# New versions: Nako says there is one, what it brings, when it is ready and what the one just put on brought. Nothing twice.
est() { ipc mascot status; }
state() { echo "$1" >"$HOME/.versions/fresh"; mv "$HOME/.versions/fresh" "$HOME/.versions/update.json"; }
WAIT=9 ; for i in $(seq 60); do est | grep -q '0.1.1' && break; sleep .2; done
check "after updating, tells what it brought" 'Ya tienes NakarOS 0.1.1! Pequeños arreglos' est; sleep 1.2; photo updated
ipc mascot press no; check "and it is noted down" '"running":"0.1.1"' cat "$XDG_STATE_HOME/nakar/mascot.json"; sleep 1
state '{"state":"available","from":"0.1.1","to":"0.2.0","important":false,"summary":{"en":"x","es":"La música suena sin cortes."}}'
check "there is a new one, and what it brings" 'Salió NakarOS 0.2.0! La música suena sin cortes. ¿La instalo' est; check "with its buttons" '"buttons":\["update","see","no"\]' est; sleep 1.5; photo available
ipc mascot press no; sleep 1; state '{"state":"available","from":"0.1.1","to":"0.2.0","important":false,"when":2}'; sleep 2; no "and does not insist" '"says":"[^"]*0.2.0' est
state '{"state":"available","from":"0.1.1","to":"0.3.0","important":true,"summary":{"es":"x"}}'
check "if it changes something important, warns first" 'cambia algo importante' est; check "and cannot be put on without looking" '"buttons":\["see","no"\]' est; sleep 1.5; photo important
ipc mascot press see; check "opens it in Settings" 'Ajustes' ipc windows list; sleep 1
state '{"state":"failed","from":"0.1.1","to":"0.3.0","when":7}'; check "tells if it could not" 'No se pudo terminar' est; ipc mascot press no; sleep 1
state '{"state":"ready","from":"0.1.1","to":"0.3.0","version":12}'; check "tells when it is ready" 'nueva versión lista\|versión nueva\|reiniciar\|reinicies' est; check "offers to restart" '"buttons":\["restart","no"\]' est; ipc mascot press no; sleep 1
# Without Nako it is a notification. Not to be disturbed: it waits
echo '{"enabled":false}' >"$XDG_CONFIG_HOME/nakar/mascot.json"; sleep .6
state '{"state":"available","from":"0.1.1","to":"0.4.0","important":false,"summary":{"es":"Otra más."}}'; check "without Nako, as a notification" '0.4.0\|"titles":\[[^]]*NakarOS' ipc notices status; sleep .5; photo notice
echo '{"enabled":true}' >"$XDG_CONFIG_HOME/nakar/mascot.json"; ipc notices quiet true; sleep .6
state '{"state":"available","from":"0.1.1","to":"0.5.0","important":false,"summary":{"es":"Y otra."}}'; sleep 2; no "do not disturb: keeps quiet" '0.5.0' est
echo '{"notify":{"updates":false}}' >"$XDG_CONFIG_HOME/nakar/mascot.json"; ipc notices quiet false; sleep .6
state '{"state":"available","from":"0.1.1","to":"0.6.0","important":false,"summary":{"es":"Y otra."}}'; sleep 2; no "unless told not to say it" '0.6.0' est
