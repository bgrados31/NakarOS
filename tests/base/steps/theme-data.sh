# What a theme can know about the computer and the sound of each app: a theme with a widget that shows it.
mkdir -p "$HOME/data/widgets/Data" "$HOME/apps"
echo '<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8" fill="#ff4030"/></svg>' >"$HOME/red.svg"
cat >"$HOME/data/widgets/Data/Data.qml" <<'Q'
import QtQuick
import Quickshell.Io
Item {
    id: data
    required property var nakar
    property var options: ({})
    readonly property var s: nakar.system
    Component.onCompleted: s.load.watch("data", true)
    IpcHandler {
        target: "data"
        function load(): string { return `${data.s.load.present} ${data.s.load.cpu} ${data.s.load.memory} ${data.s.load.temperature}` }
        function watch(on: bool): void { data.s.load.watch("data", on) }
        function about(): string { return `${data.s.about.user} ${data.s.about.host} ${data.s.about.kernel} ${data.nakar.versions.current} ${data.nakar.captureApi.folder}` }
        function sound(id: string): string { const a = data.nakar.appSound; return `${a.playing(id)} ${a.volume(id)} ${a.muted(id)}` }
        function volume(id: string, v: real): void { data.nakar.appSound.setVolume(id, v) }
        function mute(id: string, on: bool): void { data.nakar.appSound.setMuted(id, on) }
        function pid(id: string): int { return data.nakar.apps.info(id).windows[0]?.pid ?? 0 }
        function quit(id: string, force: bool): void { data.nakar.apps.quit(id, force) }
        function weigh(pid: int): bool { data.nakar.windows.weigh(); return data.nakar.windows.memory[pid] > 1e6 }
        function visit(id: string): bool { return data.nakar.apps.visit(id) }
        function used(id: string): string { data.nakar.apps.used(id); return JSON.stringify(data.nakar.apps.usage[id]) }
        function crest(picture: string): void { data.nakar.theme.crest({picture: picture, color: "#c23a63"}) }
        function keep(key: string, value: string): string { data.nakar.theme.keep(key, value); return JSON.stringify(data.nakar.theme.kept) }
        function write(ch: string): bool { data.nakar.insertText(ch, true); return data.nakar.inserting && data.nakar.panel === "emojis" }
        function writing(): bool { return data.nakar.inserting }
        function hide(id: string, on: bool): string { data.nakar.apps.hide(id, on); return JSON.stringify(data.nakar.apps.hidden) }
    }
}
Q
echo '{"api":1,"name":"Data","icon":"grid","width":20,"height":20}' >"$HOME/data/widgets/Data/widget.json"
echo '{"api":1,"name":"Data","widgets":[{"use":"widgets/Data.qml","width":20,"height":20}]}' >"$HOME/data/theme.json"
ipc theme set "$HOME/data" >/dev/null; check "the load" '^true 0.23 0.41 52$' ipc data load
check "it is measured only while somebody watches" '"watching":\["data"\]' ipc panel status; ipc data watch false; check "and not after" '"watching":\[\]' ipc panel status
check "who, on what, and where captures go" '^ana nakar 7\.3\.1 0\.1\.1 /.*/Capturas$' ipc data about

check "an app that plays something" '^true 0.45 false$' ipc data sound firefox; check "and one that does not" '^false 1 false$' ipc data sound org.nakar.files
ipc data volume firefox .2; ipc data mute firefox true; check "its volume and its silence are only its own" '"volume":0.9,"muted":false.*"volume":0.2,"muted":true' ipc panel status
ipc fake set sound.streams ' []'; check "it keeps them when it stops playing" '^false 0.2 true$' ipc data sound firefox
ipc fake set sound.streams ' [{"id":20,"name":"Firefox","icon":"","program":"firefox","volume":1,"muted":false}]'; check "and what it plays later starts the same" '"id":20.*"volume":0.2,"muted":true' ipc panel status
ipc data volume firefox .6; check "turning it up lets it be heard" '^true 0.6 false$' ipc data sound firefox

# a window that could stay asking: by force it ends without a word
kwrite >/dev/null 2>&1 & demo=$!
check "a window knows its process" "^$demo\$" ipc data pid org.kde.kwrite
ipc data quit org.kde.kwrite true; wait $demo; equal "by force it ends at once" "$?" 137
kwrite >/dev/null 2>&1 & demo=$!
check "another one" "^$demo\$" ipc data pid org.kde.kwrite
check "and how much memory it takes" "^true$" ipc data weigh $demo
ipc data quit org.kde.kwrite false; wait $demo; [ $? != 137 ] && ok "asked, it closes by itself" || ko "asked, it closes by itself" ""
ipc data hide one true >/dev/null; check "an app can be put away" '^\["one","two"\]$' ipc data hide two true
check "it is remembered" '^\["one","two"\]$' cat "$XDG_CONFIG_HOME/nakar/hidden-apps.json"; check "and brought back" '^\["two"\]$' ipc data hide one false
check "the color of an icon, by its file" '^#f[0-9a-f]\{5\}$' "${NAKAR_BIN:-nakar}" image color "$HOME/red.svg"
check "an app without windows cannot be visited" "^false$" ipc data visit nobody; check "what is used is counted" '^\[1,[0-9]*\]$' ipc data used nobody
ipc data keep favorites one >/dev/null; check "a theme remembers its things" '^{"favorites":"one","place":"two"}$' ipc data keep place two
ipc theme set tide >/dev/null; sleep .5; check "in a file of its own" '"place":"two"' cat "$HOME/.local/state/nakar/themes/data.json"; ipc theme set "$HOME/data" >/dev/null
check "and has them when it comes back" '^{"favorites":"one","place":"two","more":""}$' ipc data keep more ""
ipc panel open emojis >/dev/null; check "a panel can stay open while it writes" "^true$" ipc data write "🙂"; check "until it is done" "^false$" ipc data writing

# the card of the person, for the apps, and the shades of one app
ipc data crest "file:///rank.png" >/dev/null; sleep .4; check "the apps can show the card of the person" '"picture":"file:///rank.png","color":"#c23a63","theme":"data"' cat "$XDG_RUNTIME_DIR/nakar-crest.json"
echo '{"api":1,"name":"Shades","apps":{"each":{"store":{"colors":{"nav":"red"}}}}}' >"$HOME/data/theme.json"
ipc theme set "$HOME/data" >/dev/null; check "the shades of an app are checked too" '"error":"[^"]*nav"' ipc theme status
