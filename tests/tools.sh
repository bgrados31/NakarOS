# For Python tests: re-runs the script with what it needs, taken from the same nixpkgs as the project.
# Usage, at the top of run.sh:  source ../tools.sh; con python3 _7zz …
with() {
    [[ -z ${NAKAR_INSIDE:-} ]] || return 0
    local pkgs p list=(); pkgs=$(nix eval --raw --impure --expr "(builtins.getFlake (toString $(cd .. && cd .. && pwd))).inputs.nixpkgs.outPath")
    for p in "$@"; do list+=("$pkgs#$p"); done
    exec nix shell "${list[@]}" -c env NAKAR_INSIDE=1 bash run.sh
}
: "${NAKAR_BIN:?specify where nakar is: NAKAR_BIN=…}"; export NAKAR_BIN
