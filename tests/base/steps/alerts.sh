# What happens to the computer, for a theme that announces it in its own way: one at a time, by families, and nothing of how things already were.
mkdir -p "$HOME/some"
echo 'import QtQuick; Item { required property var nakar }' >"$HOME/some/Panels.qml"
echo '{"api":1,"name":"Some","views":{"panels":"Panels.qml"},"draws":["alerts"],"panels":false}' >"$HOME/some/theme.json"
now() { ipc alerts status; }; f() { ipc fake set "$1" "$2" >/dev/null; }; done_() { ipc alerts dismiss; ipc alerts dismiss; ipc alerts dismiss; }
f battery.charging true; f battery.charging false; check "without a theme that wants them, nothing runs" '"current":null,"queue":\[\],"settled":false' now
ipc theme set "$HOME/some" >/dev/null; check "with one, they wait a moment" '"settled":false' now; sleep 4; check "and nothing is said of how things were" '"current":null,"queue":\[\],"settled":true' now
f battery.charging true; check "the charger goes in" '"kind":"plugged","tone":"good"' now; f battery.charging false; check "and out: one replaces the other" '"kind":"unplugged".*"queue":\[\]' now
f sound.out 2; check "another one waits its turn" '"kind":"unplugged".*"queue":\["output"\]' now; ipc alerts dismiss; check "and comes after" '"kind":"output".*"name":"Auriculares de Ana"' now; sleep 3.6; no "and goes by itself" '"kind":"output"' now
f battery.level .2; check "low battery" '"kind":"low","tone":"warn","level":0.2' now; f battery.level .19; f battery.level .1; check "lower" '"kind":"lower"' now; f battery.level .05; check "about to run out, before anything else" '"kind":"critical","tone":"urgent".*"stays":true' now
sleep 4; check "that one stays" '"kind":"critical"' now; f battery.charging true; check "until the charger is in" '"kind":"plugged".*"queue":\[\]' now; done_
notifies NakarOS battery-low 'Batería baja' 'Queda poca'; check "an ordinary notice still comes" '"count":1' ipc notices status; ipc notices clear
busctl --user call -- org.freedesktop.Notifications /org/freedesktop/Notifications org.freedesktop.Notifications Notify 'susssasa{sv}i' NakarOS 0 battery-low 'Batería baja' 'Queda poca' 0 1 x-nakar-kind s battery -1 >/dev/null; sleep .4; check "but not the one the theme has already said" '"count":0' ipc notices status
f bluetooth.all ' [{"id":"a","name":"Auriculares de Ana","kind":"headset","connected":false,"paired":true,"busy":false,"battery":0.8}]'; check "a device goes" '"kind":"deviceGone"' now
f bluetooth.all ' [{"id":"a","name":"Auriculares de Ana","kind":"headset","connected":true,"paired":true,"busy":false,"battery":0.12}]'; check "and comes back, with little battery" '"kind":"device",.*"queue":\["deviceLow"\]' now; done_
ipc theme reset >/dev/null; check "with another theme, silence again" '"settled":false' now
