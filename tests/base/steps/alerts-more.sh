# The rest of what a theme can announce: the network, the heat, the disks and the USB sticks.
mkdir -p "$HOME/some"
echo 'import QtQuick; Item { required property var nakar }' >"$HOME/some/Panels.qml"
echo '{"api":1,"name":"Some","views":{"panels":"Panels.qml"},"draws":["alerts"],"panels":false}' >"$HOME/some/theme.json"
now() { ipc alerts status; }; f() { ipc fake set "$1" "$2" >/dev/null; }; done_() { ipc alerts dismiss; ipc alerts dismiss; ipc alerts dismiss; }
ipc theme set "$HOME/some" >/dev/null; check "it loads" '"error":""' ipc theme status; sleep 4.4; check "ready" '"settled":true' now
f network.on '""'; sleep 2; f network.on '"Casa"'; sleep 4.6; check "a cut of two seconds is not worth saying" '"current":null' now; f network.on '""'; sleep 5; check "without network" '"kind":"offline"' now; f network.on '"Casa"'; check "and back" '"kind":"online".*"name":"Casa"' now; done_
f warnings ' {"hot":97,"disks":[{"path":"/","free":41000000000,"size":500000000000,"level":10}]}'; check "the heat and the disk" '"kind":"hot".*"degrees":97.*"queue":\["disk"\]' now; done_; f warnings ' {"hot":97,"disks":[{"path":"/","free":41000000000,"size":500000000000,"level":10}]}'; sleep .3; check "said once" '"current":null' now
ipc alerts drive '{"ev":"add","label":"FOTOS","dev":"/dev/sdz1"}'; check "a USB stick" '"kind":"drive".*"name":"FOTOS","opens":true' now; ipc alerts drive '{"ev":"pulled","label":"FOTOS","disk":"/dev/sdz"}'; check "pulled out without ejecting it" '"kind":"drivePulled","tone":"warn"' now; done_
