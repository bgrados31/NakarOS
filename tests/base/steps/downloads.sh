# NEEDS: LIMIT=90
# What is downloaded: in a single balloon, when it is whole, and it leaves on its own.
est() { ipc mascot status; }
D=$HOME/Descargas; mkdir -p "$D"; sleep 6.5; ipc mascot quiet; sleep .6
# As Firefox does it: the final name, empty, from the beginning, and the rest in another file
: >"$D/informe.pdf"; echo half >"$D/informe.Xy12Ab.pdf.part"; sleep 2; no "halfway, it says nothing" 'informe' est
mv "$D/informe.Xy12Ab.pdf.part" "$D/informe.pdf"; check "whole, it says so" 'informe.pdf' est; check "and offers to open it" '"buttons":\["open","show"\]' est; sleep 1; photo one
echo x >"$D/foto.jpg"; check "another one while it is open is counted" '2 descargas' est; check "with the latest" 'foto.jpg' est
for i in 1 2 3; do echo x >"$D/cancion $i.mp3"; done; check "several at once, too" '5 descargas' est; sleep 1; photo several
sleep 11; check "it leaves on its own" '"says":""' est
echo x >"$D/otra.zip"; check "the next one starts again" 'otra.zip' est; no "without the ones before" 'descargas' est
