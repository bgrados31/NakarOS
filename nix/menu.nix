# Boot menu artwork (GRUB): background, symbol, icons, fonts, and what is seen while the choice opens. Used by both the installed system and the installation disc.
{ runCommand, lib, librsvg, imagemagick, grub2
, account ? "Opening your choice in %d s", help ? "Arrows to choose · Enter to open" }:
runCommand "nakaros-menu" { nativeBuildInputs = [ librsvg imagemagick grub2 ]; } ''
  mkdir -p $out/icons; cd $out
  substitute ${../brand/menu/theme.txt} theme.txt --replace-fail '@account@' ${lib.escapeShellArg account} --replace-fail '@help@' ${lib.escapeShellArg help}
  # GRUB only supports non-interlaced 8-bit PNGs
  magick ${../themes/tide/wallpapers/abyss.jpg} -resize 1920x1200^ -gravity center -extent 1920x1200 -fill black -colorize 38 -strip -interlace none -depth 8 PNG24:background.png
  rsvg-convert -w 112 ${../brand/symbol-nacre.svg} -o symbol.png
  # From choosing until the start-up screen (brand/boot/nakaros.script) takes over: its same colors and nothing else. GRUB stretches this picture to the
  # shape of each screen, and anything drawn on it would come out flattened; the symbol appears right after, where the size is known
  magick -size 1920x1200 -depth 16 gradient:'#07262f-#04171d' -strip -interlace none -depth 8 PNG24:opening.png
  piece() { # name, fill, border, radius: a 9-slice box
    echo "<svg xmlns='http://www.w3.org/2000/svg' width='96' height='96'><rect x='.5' y='.5' width='95' height='95' rx='$4' fill='$2' stroke='$3'/></svg>" | rsvg-convert -o c.png
    local n=$1 l=$4 m; m=$((96 - 2 * l))
    cut() { magick c.png -crop $2 +repage PNG32:"$n"_$1.png; }
    cut nw "$l"x"$l"+0+0; cut n "$m"x"$l"+$l+0; cut ne "$l"x"$l"+$((96 - l))+0
    cut w "$l"x"$m"+0+$l; cut c "$m"x"$m"+$l+$l; cut e "$l"x"$m"+$((96 - l))+$l
    cut sw "$l"x"$l"+0+$((96 - l)); cut s "$m"x"$l"+$l+$((96 - l)); cut se "$l"x"$l"+$((96 - l))+$((96 - l)); rm c.png
  }
  piece option 'rgba(28,28,31,.82)' 'rgba(255,255,255,.10)' 20
  piece chosen '#f2ede6' '#f2ede6' 20
  icon() { echo "<svg xmlns='http://www.w3.org/2000/svg' width='32' height='32' fill='none' stroke='#8a8a92' stroke-width='2.4' stroke-linecap='round' stroke-linejoin='round'>$2</svg>" | rsvg-convert -o icons/$1.png; }
  rsvg-convert -w 32 ${../brand/symbol-nacre.svg} -o icons/nixos.png
  icon windows "<path fill='#3a9be8' stroke='none' d='M4 4h11v11H4zM17 4h11v11H17zM4 17h11v11H4zM17 17h11v11H17z'/>"
  icon submenu "<path d='M6 16a10 10 0 1 0 3-7.1L6 12M6 6v6h6M16 10.500v6l4 2.500'/>"
  icon firmware "<rect x='9' y='9' width='14' height='14' rx='3'/><path d='M13 4v5M19 4v5M13 23v5M19 23v5M4 13h5M4 19h5M23 13h5M23 19h5'/>"
  icon gnu-linux "<rect x='4' y='6' width='24' height='16' rx='3'/><path d='M12 27h8M16 22v5'/>"
  icon os "<rect x='4' y='6' width='24' height='16' rx='3'/><path d='M12 27h8M16 22v5'/>"
  icon turnoff "<path d='M16 5v11M9 9a10 10 0 1 0 14 0'/>"
  # Names used by the installation disc
  cp icons/nixos.png icons/installer.png; cp icons/firmware.png icons/settings.png; mv icons/turnoff.png icons/shutdown.png
  font() { grub-mkfont -n "Figtree $1" -s $2 -r 0x20-0x17f,0x2010-0x2026 -o $1-$2.pf2 ${../themes/tide/fonts}/Figtree-$1.ttf; }
  font Medium 20; font SemiBold 20; font Medium 18; font Regular 16
''
