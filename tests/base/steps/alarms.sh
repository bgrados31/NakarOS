# Alarms and timers: set in Clock and ring on the desktop, with the app closed.
# NEEDS: LIMIT=100
R=$HOME/.config/nakar/clock.json; now() { echo $(($(date +%s%3N) + ${1:-0})); }
alarm() { ipc alarms status; }
cat >$R <<J
{"alarmList":[{"id":"a","hour":"$(date -d '+3 hours' +%H:%M)","days":[],"name":"Clase","on":true,"from":$(now)}],
 "timerList":[{"id":"t","name":"Pasta","total":2000,"end":$(now 2500)}]}
J
no "knows when the next one is" '"next":0' alarm
ipc notices quiet true; check "the timer rings on time, even in Do Not Disturb" '"ringing":\["timer-t"\]' alarm; check "and pops up" '"fresh":1' ipc notices status; check "with its sound" '"sound":"timer.ogg"' alarm; sleep .8; photo plays
ipc notices press timer-t stop; check "Stop silences it" '"ringing":\[\]' alarm; check "and removes the notification" '"count":0' ipc notices status
echo "{\"timerList\":[{\"id\":\"q\",\"name\":\"\",\"total\":500,\"end\":$(now 600)}]}" >$R; check "another one rings" 'timer-q' alarm; echo '{}' >$R; check "removing it in Clock silences it" '"ringing":\[\]' alarm; check "and removes its notification" '"count":0' ipc notices status
# an alarm that is due now: set a while ago for the next minute
sleep 1; H=$(date -d '+1 minute' +%H:%M); echo "{\"alarmList\":[{\"id\":\"b\",\"hour\":\"$H\",\"days\":[0,1,2,3,4,5,6],\"name\":\"\",\"on\":true,\"from\":0}]}" >$R
ipc panel open today; sleep 1; photo today; key 1
for i in $(seq 65); do alarm | grep -q alarm-b && break; sleep 1; done; [ "$(date +%H:%M)" = "$H" ] && ok "the alarm rings on its minute" || ko "the alarm rings on its minute" "$(date +%H:%M:%S) $H"; sleep .8; photo alarm
ipc notices press alarm-b later; check "5 more minutes" '"ringing":\[\],"later":1' alarm
