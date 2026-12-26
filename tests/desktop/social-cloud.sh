# The cloud of Social and its sign-in, running here for a test: source it and call `cloud FOLDER`. From then on NAKAR_SOCIAL points to it, and whoever
# FOLDER/who says is the one that signs in. `cloud_tools FOLDER` leaves there what it needs, for the tests that run without nix.
cloud_tools() {
    ln -sfn "${WRANGLER:-$(nix build nixpkgs#wrangler --no-link --print-out-paths)/bin/wrangler}" "$1/wrangler"
    ln -sfn "${NODE:-$(nix shell nixpkgs#nodejs -c sh -c 'command -v node')}" "$1/node"
}
cloud() {
    local at=$1 tools=${2:-$1} repo port; repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd); port=$((20000 + RANDOM % 20000)); local door=http://127.0.0.1:$((port + 2))
    mkdir -p "$at"; [[ -e $tools/wrangler ]] || cloud_tools "$tools"
    cp "$repo"/cloud/social/{worker.js,wrangler.jsonc} "$at"
    printf 'ROOT=first\nPEPPER=pepper\nISSUER=%s\nCLIENT=app\n%s' "$door" "${PAGE:+PAGE=$PAGE$'\n'}" >"$at/vars"; echo '{}' >"$at/who"
    "$tools/node" "$repo/tests/desktop/social-door.mjs" $((port + 2)) "$at/who" >"$at/door.log" 2>&1 &
    (cd "$at" && HOME=$at XDG_CONFIG_HOME=$at/.config WRANGLER_SEND_METRICS=false exec "$(readlink -f "$tools/wrangler")" dev --port $port --ip 127.0.0.1 --inspector-port $((port + 1)) --persist-to "$at/cloud" --env-file "$at/vars") >"$at/cloud.log" 2>&1 &
    export NAKAR_SOCIAL=http://127.0.0.1:$port
    for ((i = 0; i < 100; i++)); do curl -s -m 1 "$NAKAR_SOCIAL/1/door" 2>/dev/null | grep -q issuer && return; sleep .2; done
    echo "✘ the cloud did not start"; tail -5 "$at/cloud.log"; return 1
}
