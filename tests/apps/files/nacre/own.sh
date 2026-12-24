# With the NakarOS look, grouping by type like the other one: so the same tests apply. The part that does not want it starts with `suelto`.
mkdir -p "$HOME/.local/state/nakar"; echo '{"grouped":true}' >"$HOME/.local/state/nakar/files.json"
loose() { rm "$HOME/.local/state/nakar/files.json"; }
