#!/usr/bin/env bash
# Paquetes test files. Usage: material.sh FOLDER
set -euo pipefail
cd "$1"; mkdir -p inside/Fotos/verano inside/Textos sueltos
for i in 1 2 3; do magick -size 640x420 plasma:tomato-steelblue -seed $i inside/Fotos/"foto $i.jpg"; done
magick -size 800x500 gradient:gold-teal inside/Fotos/verano/playa.png
printf 'Hola\nSegunda línea\n' >inside/leeme.txt; seq 40000 >inside/Textos/numeros.txt; echo '# Notas' >inside/Textos/notas.md; echo one >inside/"año ñandú.txt"
head -c 300000 /dev/urandom >inside/datos.bin
cd inside
7z a -bso0 ../viaje.zip . ; 7z a -bso0 -p'clave 1' ../secreto.zip leeme.txt Textos; 7z a -bso0 -pabc -mhe=on ../oculto.7z leeme.txt Textos; 7z a -bso0 ../todo.7z .
tar -czf ../linux.tar.gz *; 7z a -bso0 -v200k ../partes.zip datos.bin leeme.txt
cd ..; head -c 9000 viaje.zip >roto.zip; (cd inside; 7z a -bso0 ../uno.zip leeme.txt)
echo a >sueltos/a.txt; echo b >sueltos/b.txt; cp inside/Fotos/"foto 1.jpg" sueltos/
