# What is seen from choosing in the boot menu until the start-up screen (brand/boot/nakaros.script) takes over, which can be several seconds: the same
# colors, and the symbol in the same place. GRUB stretches the picture to the screen, and does not say which shape it has: there is one for each,
# by its width for every 100 of height, and the installed system puts the one of its screen (nix/boot.nix). `opening.png`, for whoever cannot
# know, lies between 16:9 and 16:10: in both it is less than 6 % off.
{ runCommand, librsvg, imagemagick }:
runCommand "nakaros-opening" { nativeBuildInputs = [ librsvg imagemagick ]; } ''
  mkdir $out; cd $out
  rsvg-convert -w 180 ${../brand/symbol-nacre.svg} -o /build/symbol.png
  for shape in 125 133 150 160 169 178 237 356; do
    magick -size $((shape * 12))x1200 -depth 16 gradient:'#07262f-#04171d' /build/symbol.png -geometry +$((shape * 6 - 90))+414 -composite -strip -interlace none -depth 8 PNG24:$shape.png
  done
  mv 169.png opening.png
''
