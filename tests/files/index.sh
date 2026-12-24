#!/usr/bin/env bash
source "$(dirname "$0")/environment.sh"
dbus-run-session -- bash -eu <<'BUS'
tinysparql endpoint -d "$HOME/indice" -o nepomuk -b org.freedesktop.LocalSearch3 &
pid=$!
trap 'kill "$pid"; wait "$pid" || true' EXIT
gdbus wait --session --timeout 4 org.freedesktop.LocalSearch3
echo hola >"$HOME/hola.txt"
tinysparql query -b org.freedesktop.LocalSearch3 -u -q "INSERT DATA { <urn:prueba> a nfo:PlainTextDocument ; nie:plainTextContent 'hola ejemplo' ; nie:isStoredAs <file://$HOME/hola.txt> . <file://$HOME/hola.txt> a nfo:FileDataObject ; nie:url 'file://$HOME/hola.txt' . }"
"$NAKAR" files content "$HOME" hola | python3 -c 'import json,sys; v=json.load(sys.stdin); assert v["index"] and "«hola»" in v["items"][0]["snip"],v; print("Índice OK")'
BUS
