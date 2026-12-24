# Wallpapers: picking them, dark mode, custom ones and the desktop menu.
check "shows the theme's wallpaper" 'lagoon.jpg' ipc wallpaper status; photo day
right 500 400; sleep .8; photo menu; key 108 28; check "the desktop menu leads to wallpapers" '"panel":"background"'; sleep 1; photo choose
click 660 120; sleep .3; check "one is chosen" '"chosen":"theme:pearl"' ipc wallpaper status
ipc wallpaper set theme:silk; ipc mode set dark; check "at night uses its night version" 'aurora.jpg' ipc wallpaper status; sleep 1; photo night
cp "$NAKAR_DATA/themes/tide/wallpapers/sunset.jpg" "$HOME/Mi foto ñ.jpg"; nakar background "$HOME/Mi foto ñ.jpg"; check "a custom image" 'Mi%20foto%20%C3%B1.jpg' ipc wallpaper status
cp "$NAKAR_DATA/themes/tide/wallpapers/spring-tide.mp4" "$HOME/mio.mp4"; nakar background "$HOME/mio.mp4"; check "a video, with a still frame for the glass" 'still":"[^"]*nakar/background-.*jpg' ipc wallpaper status
nakar background theme; check "and back to the theme's" 'abyss.jpg' ipc wallpaper status
