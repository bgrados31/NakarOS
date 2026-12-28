# With two monitors, the picker opens on the one where the person is, and measures from its corner.
# NEEDS: SCREENS=2
sleep 1; relocate 2100 400; click 2100 400; sleep .4; key 99; check "opens on the second" '"active":true.*"screen":"Virtual-1"' ipc capture status; sleep .4; photo two
drag 1600 200 1900 420; check "and takes it from there" '"lastZone":{"h":220,"screen":"Virtual-1","w":300,"x":200,"y":200}' ipc capture status
key 1; relocate 300 400; click 300 400; sleep .4; key 99; check "and on the first" '"screen":"Virtual-0"' ipc capture status; key 1
