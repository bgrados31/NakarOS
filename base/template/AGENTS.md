# A NakarOS theme

This folder is a theme. `theme.json` holds the data (colors, font, wallpaper, layout) and the `.qml` files draw the UI.
The full guide is the `nakaros` skill; if it is not loaded, find it with `nakar agents path` and start with its `SKILL.md`.

- Only edit files in this folder. Leave the base untouched; if something is missing, say so.
- Take colors from `nakar.theme.colors`, never hardcode them in a `.qml` file. Also provide night colors under `dark`.
- The base supplies the control center, other panels, and notifications if the theme does not draw them: a custom bar only needs a button calling `nakar.show("control")`.
- `nakar theme icons` lists icon names. Remove sample widgets if they duplicate your bar.
- `nakar theme review .` checks the data immediately. `nakar theme test .` opens it in isolation and saves screenshots: inspect them before calling it done.
- `nakar theme use ID` activates it for real; `nakar theme use tide` restores the default.
