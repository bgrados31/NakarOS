# Source it first. The tests run in Spanish, so each one also proves that languages/es.json reaches the screen;
# NAKAR_LANGUAGE=en_US.UTF-8 runs them in another language.
export NAKAR_LANGUAGE=${NAKAR_LANGUAGE:-es_CO.UTF-8}
NAKAR_LANGUAGES=$(cd "$(dirname "${BASH_SOURCE[0]}")/../languages" && pwd); export NAKAR_LANGUAGES LANG=$NAKAR_LANGUAGE LC_ALL=$NAKAR_LANGUAGE
# The Qt plug-in that reads them, for what draws windows: built once for a whole run and put before the ones of the session.
# NAKAR_WINDOWS_BUILT: the result of nix/windows.nix, to test the one of this folder and not the one of the system.
screens() {
    [[ -z ${NAKAR_QT_PLUGINS:-} ]] || return 0
    local built session; built=$(nix build "${NAKAR_LANGUAGES%/*}#nakar-language" --no-link --print-out-paths)
    session=$(systemctl --user show-environment | sed -n 's/^QT_PLUGIN_PATH=//p')
    export NAKAR_LANGUAGE_QT=$built NAKAR_QT_PLUGINS=${NAKAR_WINDOWS_BUILT:+$NAKAR_WINDOWS_BUILT/lib/qt-6/plugins:}$built/lib/qt-6/plugins:${session:-/run/current-system/sw/lib/qt-6/plugins}
}
