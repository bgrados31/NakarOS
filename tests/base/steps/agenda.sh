# The person's events with their reminders, and the holidays of their country: on time, once, and nothing is told twice.
A=$XDG_CONFIG_HOME/nakar/agenda.json; agenda() { ipc agenda status; }; est() { ipc notices status; }; on() { ipc agenda on "$1"; }
[ -s "$A" ] && ok "it starts empty" || ko "it starts empty" "$A"
ipc agenda choose CO; check "a country is chosen" '"place":"CO"' agenda
check "a fixed holiday" '"holiday":"Navidad"' on 2026-12-25; check "one that moves to Monday" 'Todos los Santos' on 2026-11-02; check "one that goes with Easter" 'Viernes Santo' on 2027-03-26; check "a working day is not one" '"holiday":""' on 2026-11-03
ipc agenda choose US; check "each country has its own" 'Acción de Gracias' on 2026-11-26; ipc agenda choose none; check "or none" '"holiday":""' on 2026-12-25
ipc agenda choose auto; check "or the one of the place it is in" '"country":"auto"' agenda
[ -z "$(ipc agenda save '{"title":" ","date":"2026-10-11"}')$(ipc agenda save '{"title":"x","date":"mañana"}')$(ipc agenda save '{"title":"x","date":"2026-10-11","time":"25:00"}')" ] && ok "without a name, a day or a real hour it is not kept" || ko "without a name, a day or a real hour it is not kept" "$(agenda)"
ipc agenda save '{"id":"w","title":"Guitarra","date":"2026-10-07","time":"18:00","repeat":"week"}' >/dev/null; ipc agenda save '{"id":"m","title":"Internet","date":"2026-10-31","repeat":"month"}' >/dev/null; ipc agenda save '{"id":"y","title":"Cumple","date":"2024-02-29","repeat":"year"}' >/dev/null
check "every week" 'Guitarra' on 2026-10-14; check "not before it began" '"events":\[\]' on 2026-09-30; check "every month, on its last day if it is shorter" 'Internet' on 2026-11-30; check "every year, even on 29 February" 'Cumple' on 2027-02-28
check "all of it is written down" 'Guitarra' cat "$A"; check "an event with no reminder says nothing" '"count":0' est
# one an hour from now, to be told an hour before: due already when it is kept, so it is not told at once; moved to the file by hand, it is
at=$(date -d '+50 min' '+%F %H:%M'); ipc agenda save "{\"id\":\"s\",\"title\":\"Dentista\",\"date\":\"${at% *}\",\"time\":\"${at#* }\",\"remind\":60}" >/dev/null; ipc agenda check; sleep .5; check "what was already due when it was written is not told" '"count":0' est
jq '.told=[]' "$A" >"$A.new" && mv "$A.new" "$A"; check "a reminder pops up and waits for an answer" '"count":1,"fresh":1' est; sleep .6; photo reminder
ipc agenda check; sleep .4; check "it is told only once" '"count":1' est
ipc notices press event-s later; check "it can wait ten minutes" '"later":1' agenda; check "and goes away meanwhile" '"count":0' est
old=$(date -d '-3 hours' '+%F %H:%M'); jq --arg d "${old% *}" --arg t "${old#* }" '.told=["s@"+.events[-1].date]|.events+=[{id:"o",title:"Pasado",date:$d,time:$t,remind:0,repeat:""}]' "$A" >"$A.new" && mv "$A.new" "$A"; check "it is read again when the file changes" 'Pasado' agenda; sleep .5; check "what was over hours ago is not told" '"count":0' est
ipc agenda remove s; no "an event can be removed" Dentista agenda
