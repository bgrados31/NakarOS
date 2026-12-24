# NEEDS: LIMIT=100
# Nako with connected accounts: asks the agent only with permission, notifies about new PRs once, and reviews the one asked. With a fake `claude` and `gh`.
est() { ipc mascot status; }; C="$XDG_CONFIG_HOME/nakar/mascot.json"; pr=https://github.com/a/b/pull
cat >"$HOME/bin/claude" <<'X'
#!/usr/bin/env bash
printf '%s\n' "$*" >>"$HOME/claude.args"; e=$(cat); printf '%s\n' "$e" >>"$HOME/claude.enters"; sleep .4
if [[ $e == *'```diff'* ]]; then printf 'Hay que cambiar una cosa antes de unirla.\n\n## a.rs:3\n%s\n' "$(printf 'Se divide entre cero si la lista viene vacía. %.0s' {1..9})"; else echo "La capital de Australia es Canberra."; fi
X
cat >"$HOME/bin/gh" <<'X'
#!/usr/bin/env bash
case "$1 $2" in
"api graphql") cat "$HOME/gh.json" ;;
"pr view") echo '{"title":"Arreglo","body":"Cierra el fallo"}' ;;
"pr diff") echo '+let x = 1 / 0;' ;;
"auth status") ;;
esac
X
printf '#!/usr/bin/env bash\necho "$1" >>"$HOME/open"\n' >"$HOME/bin/xdg-open"; chmod +x "$HOME"/bin/{claude,gh,xdg-open}
data() { printf '{"data":{"viewer":{"login":"yo"},"review":{"nodes":[%s]},"mine":{"nodes":[%s]}}}' "$1" "$2" >"$HOME/gh.json"; }
one='{"number":1,"title":"Menú nuevo","url":"'$pr/1'","author":{"login":"eva"},"repository":{"nameWithOwner":"a/b"}}'
mine='{"number":2,"title":"Arreglo","url":"'$pr/2'","repository":{"nameWithOwner":"a/b"},"mergeable":"MERGEABLE","headRefOid":"x","commits":{"nodes":[{"commit":{"statusCheckRollup":{"state":"FAILURE"}}}]}}'
data "$one" ""
sleep 7
ipc mascot ask "cuál es la capital de Australia"; check "without an agent, does not know" 'no sé hacerlo\|No te entendí\|Se me escapó' est; no "and asks no one" 'claude' ls "$HOME/claude.args"
echo '{"agent":{"kind":"claude"}}' >"$C"; sleep .8
ipc mascot ask "cuál es la capital de Australia"; check "with an agent, asks permission" 'pregunto a Claude' est; no "before sending anything" 'Australia' cat "$HOME/claude.enters"; sleep .5; photo permission
ipc mascot ask "sí"; check "and with a yes it answers" 'Canberra' est; check "without tools" 'tools  --strict-mcp-config --safe-mode' cat "$HOME/claude.args"; check "and only receives the sentence" "^cuál es la capital de Australia$" cat "$HOME/claude.enters"
ipc mascot home; sleep 2.5
echo '{"agent":{"kind":"claude"},"notify":{"github":true}}' >"$C"; check "notifies about waiting PRs" '1 PR esperando' est; photo wait_for
ipc mascot press later; sleep .6; check "and notes it down" "review:$pr/1" cat "$XDG_STATE_HOME/nakar/mascot.json"; ipc mascot home; sleep 2
data "$one" "$mine"; ipc mascot news; check "a new one is reported once" 'Fallaron las pruebas de «Arreglo»\|en rojo' est; check "and offers to review it" '"open","review","later"' est; sleep .5; photo fails
ipc mascot press review; check "takes it away" 'Te aviso cuando esté' est; check "returns with the important bits" 'Hay que cambiar una cosa' est; check "and the saved review" '"read","open"' est; sleep .5; photo reviewed
ipc mascot press read; sleep .5; check "that can be read in full" 'Nako/Revisión.*\.md' cat "$HOME/open"; check "with everything" 'divide entre cero' sh -c 'cat "$HOME"/Documentos/Nako/*.md'
ipc mascot ask "qué pr tengo"; check "summarizes if asked" '1 por revisar, 1 con pruebas que fallan' est
