# Tidies the menu written by NixOS: plain names, other systems after NakarOS, and older versions and firmware at the end.
# A block runs from "menuentry … {" or "submenu … {" to its closing brace; submenus may contain others.
function clean(l) {
    sub(/^submenu "[^"]* - All configurations"/, "submenu \"" previous "\"", l)
    if (l ~ /^menuentry '/ && l ~ /osprober/) {
        sub(/^menuentry 'Windows (Boot Manager|Recovery Environment)/, "menuentry 'Windows", l)
        sub(/ \(on [^)]*\)'/, "'", l)
    }
    if (l ~ /^submenu 'Advanced options for /) sub(/ \(on [^)]*\)'/, "'", l)
    return l
}
{ lines[NR] = $0; if ($0 ~ /^menuentry '.*osprober/) others = 1 }
END {
    for (i = 1; i <= NR; i++) {
        l = lines[i]
        if (!others && l ~ /^[ \t]*set timeout=/ && l !~ /timeout=1$/ && delay > 3) sub(/timeout=[0-9]+/, "timeout=3", l)
        if (l ~ /^[ \t]*set theme=.*\/grub\//) {
            t = l; sub(/.*set theme=/, "", t); sub(/\/grub\/.*/, "/grub/nakar-theme/theme.txt", t)
            l = l "\n  if [ -f " t " ]; then set theme=" t "; fi"
        }
        if (depth == 0 && l ~ /^(menuentry|submenu) .*\{[ \t]*(fwsetup[ \t]*\})?$/) aside = l ~ /All configurations"/ ? 1 : (l ~ /--class firmware/ ? 2 : 0)
        text = (depth == 0 || !aside ? clean(l) : l) "\n"
        if (aside == 2) firmware = firmware text; else if (aside) tail = tail text; else printf "%s", text
        if (l ~ /\{[ \t]*$/) depth++
        else if (l ~ /^[ \t]*\}[ \t]*$/ && depth > 0) depth--
        if (depth == 0) aside = 0
    }
    printf "%s", tail firmware
}
