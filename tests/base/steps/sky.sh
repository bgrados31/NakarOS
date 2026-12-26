# NEEDS: LIMIT=100
# Weather: without a city it connects to nothing; with one, the widget shows it and Nako answers, notifies and bundles up. With a fake `curl`.
cat >"$HOME/bin/curl" <<'X'
#!/usr/bin/env bash
echo "$*" >>"$HOME/curl.args"
case "$*" in
*geocoding*) echo '{"results":[{"name":"Valencia","latitude":39.46975,"longitude":-0.37739,"country_code":"ES","admin1":"Comunidad Valenciana","country":"España"},{"name":"Valencia","latitude":10.16202,"longitude":-68.00765,"country_code":"VE","admin1":"Carabobo","country":"Venezuela"}]}' ;;
*) cat "$HOME/sky.json" ;;
esac
X
chmod +x "$HOME/bin/curl"
t=$(( $(date +%s) / 3600 * 3600 )); d=$(( t / 86400 * 86400 ))
data() { jq -nc --argjson t $t --argjson d $d --argjson g "$1" --argjson c "$2" --argjson l "$3" '{utc_offset_seconds:0,current:{temperature_2m:$g,apparent_temperature:($g-3),weather_code:$c,is_day:1,wind_speed_10m:12,relative_humidity_2m:70},
  hourly:{time:[range(24)|$t+.*3600],temperature_2m:[range(24)|$g+(.%5)],precipitation_probability:[range(24)|if .==2 then $l else 5 end],weather_code:[range(24)|[$c,2,61,3,0][.%5]],is_day:[range(24)|if .<9 then 1 else 0 end]},
  daily:{time:[range(6)|$d+.*86400],weather_code:[$c,61,2,71,0,95],temperature_2m_max:[range(6)|$g+4+.],temperature_2m_min:[range(6)|$g-4+.],precipitation_probability_max:[10,80,5,60,0,90]}}' >"$HOME/sky.json"; }
data 5 3 80; sky() { ipc sky status; }; est() { ipc mascot status; }
put() { nakar desktop widgets put tide nakar:Weather "$1" >/dev/null; }
put '{"x":"left","y":"top","dx":20,"dy":20,"width":320,"height":184}'; sleep 1; photo sin-city
no "without a city it connects to nothing" . ls "$HOME/curl.args"
# Type in the widget: v a l e n c i a
click 180 160; sleep .3; key 47 30 38 18 49 46 23 30; sleep 1; photo search
key 28; check "is chosen by typing it" '"name":"Valencia"' sky; check "and the weather is shown" '"degrees":5' sky
check "only the city coordinates are sent" 'latitude=39.47' cat "$HOME/curl.args"
sleep 1; photo with-time
check "Nako notifies about the rain" 'llover sobre\|Lluvia a eso' est; sleep 1; check "and is bundled up" 'scarf' est; photo nako
ipc mascot ask "qué tiempo hace"; check "answers" '5 grados en Valencia. Nublado' est
ipc mascot ask "va a llover hoy?"; check "and if it will rain" 'Sí, a eso de las\? ' est
ipc mascot ask "qué tiempo hará mañana"; check "and tomorrow" 'Mañana, lluvia, entre 2 y 10 grados. Puede llover: 80 %' est
put '{"width":640,"height":368}'; sleep .8; photo big-light; put '{"width":320,"height":184}'
ipc mode set dark; put '{"options":{"show":"days"}}'; sleep 1; photo days-dark
put '{"width":640,"height":368}'; sleep .8; photo big; put '{"width":200,"height":110}'; sleep .8; photo small
nakar sky remove >/dev/null; check "can be removed" '^{}$' sky; no "without a trace" . ls "$XDG_CONFIG_HOME/nakar/sky.json"
ipc mascot ask "qué clima hace"; check "without a city, asks which one" 'En qué ciudad' est
ipc mascot ask "Valencia"; check "and that is enough" 'Apuntado: Valencia' est
