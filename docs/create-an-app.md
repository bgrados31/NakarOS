# Creating an app for NakarOS

An app is a folder under `apps/` containing a `shell.qml`. It is launched with `nakar app NAME [FILE]`.
Every app inherits its colors, fonts, and shapes from the active theme. No app hardcodes colors from a specific theme.

## Structure

| Location | Responsibility |
|---|---|
| `apps/NAME/` | Logic and UI specific to that app |
| `apps/NAME/nacre/` and `tactical/` | Its two visual faces: the NakarOS design and the angular theme design |
| `components/Nakar/Nacre/` | NakarOS design building blocks: islands, title bar, search bar, round button, glass surface, tabs, folder and file graphics |
| `components/Nakar/Files/` | Displaying and managing files: grid and list views, selection, drag-and-drop, quick look, info sheet, path bar, places, clipboard, folder picker. Used by Files and Archives |
| `components/Nakar/Panels/` | Desktop panels: control center, today, session, clipboard, notifications. For themes, not apps |
| `components/Nakar/Parts/` | Components shared by more than one app: window, header, tabs, bar and buttons, menu, prompts, dialog, notice, data rows, checkboxes, icons |
| `rust/` | File and system operations, implemented in the `nakar` binary |

**Before drawing a button or dialog, check `components/Nakar/Parts/qmldir`.** If a component already exists but is missing
something, extend it there. If something is needed in a second app, move it there instead of copying it.

**The two faces are genuinely different designs, not the same layout with different colors.** `shell.qml` is the engine:
state, actions, and keyboard shortcuts. `Theme.face` selects which `Face.qml` loads. Any new feature goes in the engine and works in both faces.

## Files in the app folder

- `shell.qml`: `AppWindow` holding state, actions, and keyboard shortcuts. Starts with `//@ pragma AppId org.nakar.NAME`.
  Receives the target file via `NAKAR_FILE` and listens on an `IpcHandler` named after the app.
- `org.nakar.NAME.desktop`: display name, icon, and supported file types.
- `single` (empty file): single-instance mode. Opening another file forwards it to the existing window and brings it to the front.

App state is saved in `~/.local/state/nakar/NAME.json`. To call the Rust binary: `win.nakar("trash", "put", path)`.

## Rules

- Deleting always moves items to the trash and can be undone. Overwriting an existing file moves the previous version to the trash.
- Layouts follow [the design rules](design-rules.md): a single margin, everything aligned and verified against screenshots. `Theme.rim`, `Theme.under`,
  `Slab`, `SectionHead`, and `Columns` handle this out of the box, and `rule NAME` checks it at every window size.
- Errors are reported inside the window in plain language.
- Everything works with both keyboard and mouse. Closing a dialog returns keyboard focus to the window.
- Narrow and short windows must work too: at least 320 × 640 and 700 × 260.
- Store video or audio URLs in a string property. Reassigning the same URL causes Qt to stop playback.

## Testing

    NAKAR_BIN=… FONTS=… tests/apps/run.sh gallery THEME_FOLDER OUTPUT [PART…]

Each part (`tests/apps/NAME/*.steps`) runs on its own virtual desktop with real key presses, clicks, and
drags. Helpers shared across parts go in `common.sh` (either the global one or the app's).
If both faces behave the same, one test suite is enough; otherwise, the NakarOS face tests go in `nacre/`. Also inspect the screenshots in `OUTPUT/sizes_*`: a ✔ does not guarantee the UI looks right. Test with two different themes.
