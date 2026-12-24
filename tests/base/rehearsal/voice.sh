#!/usr/bin/env bash
# The fake voice engine: "hears" whatever is in ~/said and logs to ~/orders what it is asked. Same words as `nakar voice engine`.
echo '{"ready":true}'
while read -r l; do
    echo "$l" >>"$HOME/orders"
    case $l in
    *'"listens":true'*)
        echo '{"hearing":true}'; sleep .3; echo '{"hablas":true}'; for n in 40 70 95 60; do echo "{\"level\":$n}"; sleep .15; done; sleep .5
        d=$(head -1 "$HOME/said" 2>/dev/null); sed -i 1d "$HOME/said" 2>/dev/null
        if [[ -n $d ]]; then echo "{\"text\":\"$d\"}"; else echo '{"nothing":true}'; fi; echo '{"hearing":false}' ;;
    *'"say":'*) echo '{"speaking":true}'; echo '{"mouth":90}'; sleep 1.8; echo '{"mouth":0}'; echo '{"speaking":false}' ;;
    esac
done
