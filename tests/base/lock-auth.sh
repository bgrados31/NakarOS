#!/usr/bin/env bash
# Mandatory test of the PAM state machine in `LockScreen.qml` with a fake `authenticator`
# that emits the real Plasma 6.8 signals (`onFailed`, `onSucceeded`, `onPamTimeoutChanged`,
# `onInfoMessageChanged`, `onErrorMessageChanged`, `onPromptChanged`, `onPromptForSecretChanged`).
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"; screens
repo=$(cd "$(dirname "$0")/../.." && pwd)
W=$(mktemp -d); trap 'rm -rf -- "$W"' EXIT
mkdir -m700 "$W/run"

cat >"$W/harness.qml" <<QML
import QtQuick
import Quickshell

ShellRoot {
    id: harness

    QtObject {
        id: fakeAuth
        property string infoMessage: ""
        property string errorMessage: ""
        property string prompt: ""
        property string promptForSecret: ""
        property bool pamTimeout: false
        property bool hadPrompt: true
        property bool unlocked: false

        property int starts: 0
        property int stops: 0
        property var responses: []

        signal failed(int kind)
        signal succeeded()

        function startAuthenticating() { starts++ }
        function stopAuthenticating() { stops++ }
        // Like the real one: signals that it wants the password an instant before it can receive it
        property bool notifying: false
        function asks(msg) { notifying = true; promptForSecret = msg; notifying = false }
        function respond(pwd) { if (!notifying) responses = responses.concat([pwd]) }
    }

    property int quitCalls: 0
    property int fails: 0

    function assertEq(label, got, want) {
        if (got === want) {
            console.log("✔ " + label)
        } else {
            console.log("✘ " + label + " (got=" + JSON.stringify(got) + ", want=" + JSON.stringify(want) + ")")
            fails++
        }
    }

    Loader {
        id: loader
        source: "file://$repo/lock/org.nakar.lock/contents/lockscreen/LockScreen.qml"
        onLoaded: {
            item.testAuthenticator = fakeAuth
            item.quitFn = function() { harness.quitCalls++ }
            item.waitingTimeoutMs = 200
            runTests.start()
        }
        onStatusChanged: {
            if (status === Loader.Error) {
                console.log("✘ Failed to load LockScreen.qml")
                Qt.exit(1)
            }
        }
    }

    function findPwdField(rootItem) {
        if (!rootItem) return null
        if (rootItem.objectName === "pwdField") return rootItem
        for (let i = 0; i < rootItem.children.length; i++) {
            const f = findPwdField(rootItem.children[i])
            if (f) return f
        }
        return null
    }

    // 0. Password typed before PAM asks for it: do not respond blindly, send once it can receive
    Timer {
        id: runTests
        interval: 80
        onTriggered: {
            const ls = loader.item
            harness.findPwdField(ls).text = "pronto"
            ls.submitPassword()
            harness.assertEq("does not respond without a PAM prompt", fakeAuth.responses.length, 0)
            fakeAuth.asks("Password: ")
            harness.assertEq("nor while showing an info message, which would drop it", fakeAuth.responses.length, 0)
            theRest.start()
        }
    }
    Timer {
        id: theRest
        interval: 30
        onTriggered: {
            const ls = loader.item
            const pwd = harness.findPwdField(ls)
            harness.assertEq("when PAM asks for it, the password is sent automatically", fakeAuth.responses[0], "pronto")
            fakeAuth.failed(0)
            fakeAuth.responses = []
            harness.assertEq("finds the password field", pwd !== null, true)

            // 1. Messages from signals without arguments (onInfoMessageChanged, onErrorMessageChanged, onPromptChanged, onPromptForSecretChanged)
            fakeAuth.infoMessage = "Pon el dedo"
            harness.assertEq("onInfoMessageChanged updates statusMsg", ls.statusMsg, "Pon el dedo")
            fakeAuth.errorMessage = "Unlocking failed"
            harness.assertEq("onErrorMessageChanged translates error", ls.statusMsg, "Contraseña incorrecta. Inténtalo de nuevo.")
            fakeAuth.prompt = "Código PIN"
            harness.assertEq("onPromptChanged updates statusMsg", ls.statusMsg, "Código PIN")
            fakeAuth.promptForSecret = "Contraseña:"
            harness.assertEq("onPromptForSecretChanged clears showPassword", ls.showPassword, false)

            // 2. Failure with kind != 0 is ignored; kind == 0 clears password and calls startAuthenticating() again
            pwd.text = "bad"
            ls.submitPassword()
            harness.assertEq("sends password via respond()", fakeAuth.responses[fakeAuth.responses.length - 1], "bad")
            const startsBefore = fakeAuth.starts
            fakeAuth.failed(1)
            harness.assertEq("non-interactive failed(1) is ignored", ls.waiting, true)
            fakeAuth.failed(0)
            harness.assertEq("failed(0) clears waiting", ls.waiting, false)
            harness.assertEq("failed(0) clears the field", pwd.text, "")
            harness.assertEq("failed(0) restarts startAuthenticating() for a second attempt", fakeAuth.starts, startsBefore + 1)

            // 3. PAM timeout wait (pamTimeout): saves pendingPassword and responds when it ends
            fakeAuth.pamTimeout = true
            pwd.text = "secreta"
            ls.submitPassword()
            harness.assertEq("with pamTimeout saves pendingPassword", ls.pendingPassword, "secreta")
            fakeAuth.promptForSecretChanged()
            harness.assertEq("with pamTimeout does not call respond yet", fakeAuth.responses.length, 1)
            fakeAuth.pamTimeout = false
            harness.assertEq("when pamTimeout ends it responds automatically", fakeAuth.responses[fakeAuth.responses.length - 1], "secreta")

            // 4. Success with hadPrompt=true: calls stopAuthenticating() and quits (Qt.quit)
            fakeAuth.hadPrompt = true
            fakeAuth.succeeded()
            harness.assertEq("onSucceeded calls stopAuthenticating()", fakeAuth.stops, 1)
            harness.assertEq("onSucceeded with hadPrompt=true unlocks (quit)", harness.quitCalls, 1)

            // 5. Success without a password prompt (hadPrompt=false): shows Enter button and quits when pressed
            fakeAuth.hadPrompt = false
            fakeAuth.succeeded()
            harness.assertEq("onSucceeded with hadPrompt=false enables noPasswordReady", ls.noPasswordReady, true)
            harness.assertEq("does not close until Enter is pressed", harness.quitCalls, 1)
            ls.submitPassword()
            harness.assertEq("pressing Enter unlocks", harness.quitCalls, 2)
            ls.noPasswordReady = false

            // 6. clearPassword clears the field and resets waiting
            pwd.text = "temporal"
            ls.clearPassword()
            harness.assertEq("clearPassword clears the field", pwd.text, "")

            // 7. Watchdog: waiting never stays stuck if PAM does not answer
            pwd.text = "colgada"
            ls.submitPassword()
            harness.assertEq("waiting stays active on submit", ls.waiting, true)
            watchdogCheck.start()
        }
    }

    Timer {
        id: watchdogCheck
        interval: 320
        onTriggered: {
            const ls = loader.item
            harness.assertEq("watchdog clears waiting if PAM does not respond", ls.waiting, false)
            console.log("DONE:" + harness.fails)
            Qt.quit()
        }
    }
}
QML

systemd-run --user --wait --pipe --collect --quiet -p RuntimeMaxSec=25 -p TimeoutStopSec=3 \
    env -u DISPLAY -u SESSION_MANAGER -u DBUS_SESSION_BUS_ADDRESS -u XAUTHORITY \
    PATH="$PATH" HOME="$W" XDG_RUNTIME_DIR="$W/run" \
    DBUS_SYSTEM_BUS_ADDRESS=unix:path=/nonexistent PULSE_SERVER=unix:/nonexistent PIPEWIRE_REMOTE=/nonexistent \
    QT_QPA_PLATFORM=wayland WAYLAND_DISPLAY=nakar-auth LIBGL_ALWAYS_SOFTWARE=1 \
    QML2_IMPORT_PATH="/run/current-system/sw/lib/qt-6/qml" \
    dbus-run-session -- bash -u -s <<'X'
kwin_wayland --virtual --width 800 --height 600 --socket "$WAYLAND_DISPLAY" >"$HOME/kwin.log" 2>&1 & K=$!
trap 'kill -9 $K 2>/dev/null' EXIT
for i in $(seq 60); do [ -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" ] && break; sleep .1; done
quickshell -p "$HOME/harness.qml" >"$HOME/out.log" 2>&1 & Q=$!
for i in $(seq 60); do grep -q 'DONE:' "$HOME/out.log" 2>/dev/null && break; kill -0 "$Q" 2>/dev/null || break; sleep .1; done
kill "$Q" 2>/dev/null || true; wait "$Q" 2>/dev/null || true
sed 's/\x1b\[[0-9;]*m//g' "$HOME/out.log" | grep -E '✔|✘'
grep -q 'DONE:0' "$HOME/out.log" || { sed 's/\x1b\[[0-9;]*m//g' "$HOME/out.log" | grep -E 'WARN|ERROR' | grep -v 'qmlRegisterType' | head -20; exit 1; }
X
