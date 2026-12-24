# NEEDS: LIMIT=80
# Nothing decorative moves when nobody can see it or the battery matters; and programs do not inherit what is only for our windows.
effort() { ipc prefs status; }
cpu() { awk '{print $14+$15}' /proc/$Q/stat; }
check "with someone there, Nako is alive" '"resting":false' effort
kwrite >/dev/null 2>&1 & V=$!; check "a window opens" kwrite ipc windows list; ipc windows arrange full
check "full screen: decoration rests" '"resting":true.*"covered":true' effort
# Once what was already moving ends, nothing for four seconds in a row
still=0; for i in $(seq 30); do a=$(cpu); sleep 1; b=$(cpu); ((b - a <= 1)) && still=$((still + 1)) || still=0; ((still == 4)) && break; done
((still == 4)) && ok "and it uses nothing" || ko "still using the processor" "$((b - a)) hundredths in the last second"
kill $V; check "the window closes: moves again" '"resting":false' effort
f=$HOME/.local/share/applications; mkdir -p "$f"; printf '#!/bin/sh\nenv >"%s/inherited"\n' "$HOME" >"$HOME/outside"; chmod +x "$HOME/outside"
NAKAR_LEAN=MALLOC_CONF,NAKAR_TEST_X MALLOC_CONF=narenas:2 NAKAR_TEST_X=1 nakar run "$HOME/outside"
grep -q "^PATH=" "$HOME/inherited" && ! grep -q "MALLOC_CONF\|NAKAR_TEST_X\|NAKAR_LEAN" "$HOME/inherited" && ok "outside programs get a clean environment" || ko "leaks" "$(grep "MALLOC\|NAKAR_" "$HOME/inherited")"
