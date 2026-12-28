# The windows of an app, when hovering it on the bar: on a sheet of their own, and where they belong from the first moment
konsole --separate --nofork -e sleep 50 >/dev/null 2>&1 & konsole --separate --nofork -e sleep 50 >/dev/null 2>&1 &
check "two windows of one app" '"id":"org.kde.konsole","name":"Konsole","pinned":true,"windows":2' ipc apps dock; sleep 1; photo focused
# what is on the screen at each moment: the desktop is stopped to take the picture
for t in .44 .48 .54 .62 .90; do relocate 100 300; sleep .7; relocate 798 818; sleep $t; kill -STOP $Q; photo peek$t; kill -CONT $Q; sleep .3; done
relocate 100 300; sleep .28; kill -STOP $Q; photo peek-leaves; kill -CONT $Q; sleep .5; photo peek-gone
click 700 818; sleep .1; key 42; ok end
