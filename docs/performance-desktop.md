# NakarOS desktop performance and tuning

Reproducible benchmark: [`tests/base/performance.sh`](../tests/base/performance.sh), on a virtual KWin (`1400×860`) with the real graphics card, the official Tide theme and the `complete` quality level. `SESSION_ENV="NAME=value"` reaches KWin too, to choose the card it draws with. If the result says `CARDS=none`, the processor was drawing and the figures are worthless.

## Current measurements (December 23, 2026)

Laptop with an Intel card and a second NVIDIA one:

| Metric | KWin on Intel | KWin on NVIDIA | Target |
|---|---|---|---|
| Idle CPU, with Nako just greeted (6 s window) | 3.5 % | 4.7 % | Fades to 0 % |
| Idle PSS memory | **158 MiB** | 258 MiB | Stable, no leaks |
| PSS memory after opening Start, Control Center and Overview | 207 MiB | 315 MiB | Lazy loading |
| Start | 70 ms | 58 ms | < 100 ms |
| Control Center | 31 ms | 45 ms | < 100 ms |
| Overview (`Meta+Tab`) | 49 ms | 45 ms | < 100 ms |

What the December 23 round changed:

| | Before | After |
|---|---|---|
| Nako at rest, average of 170 s | 2.9 % of one core | 0.6 %, and 0 % under a fullscreen window |
| Desktop just started, Intel (PSS) | 248 MiB | 130–140 MiB |
| Programs of the whole system | 8,647 MB | 7,629 MB, and 1,440 MB less since December 24 |

## Spend nothing when nobody is looking

`base/Effort.qml` knows it for everyone (`nakar.effort`): `resting` is true with power saver, with 20 % battery or less while unplugged, after two minutes without touching anything, and under a fullscreen window. `hidden(screen)` says whether a window covers the wallpaper. Nako stops his idle gestures and video wallpapers pause. Any new continuous movement must obey it. Checked by `tests/base/steps/effort.sh`.

## Memory: `rust/desktop/src/lean.rs`

Quickshell starts with two allocator pools that return what they free after a second. When there is an NVIDIA card but KWin draws with another one, its driver isn't loaded either. `card.rs` asks KWin which card it uses; never guess it, because with the wrong driver the processor draws the window. These variables are only for our windows: programs are opened through `nakar run`, which removes them, so games keep the powerful card.

## Disk

- `nix/nakaros.nix` leaves out what nobody uses: the MBROLA voices, and VLC's sound backend for Phonon. `nix/nakar.nix` uses Kirigami without its development files.
- Identical files are stored once: the system looks for them every week, only when plugged in.
- Kept on purpose: `deno` (without it `yt-dlp` can't open YouTube) and the Qt 5 integration (so that old programs follow the theme).

## Principles applied to keep idle CPU at 0%

- `base/Prefs.qml` uses `FileView { watchChanges: true }` with no polling or periodic timers.
- `base/Thumb.qml` and `base/ThumbLive.qml` only open the PipeWire stream or request a `ScreenShot2` capture while the thumbnail is visible.
- `base/DesktopIcons.qml` is loaded via `Loader { active: nakar.prefs.desktop.showIcons }`: zero cost when desktop icons are disabled.
- `base/Scenery.qml` keeps the wallpaper rotation timer stopped when `rotateEnabled` is `false` and persists the last timestamp in `$XDG_STATE_HOME/nakar/rotation-last`.
- `lock/org.nakar.lock`: no blurs or continuous animations; virtual keyboard loaded on demand.

## System installation requirements (NixOS / Plasma 6)

1. **KWin shortcuts**: unbind `Alt+Tab`, `Alt+Shift+Tab`, and `Meta+Tab` in KWin's `kglobalshortcutsrc` so `base/nakar-shortcuts.desktop` handles the quick switcher and overview.
2. **Lock screen**: set `PLASMA_DEFAULT_SHELL=org.nakar.lock` (or select the `Plasma/Shell` package `org.nakar.lock` installed at `$out/share/plasma/shells/org.nakar.lock`) so `kscreenlocker` uses the NakarOS greeter.
3. **PowerDevil / suspend**: keep `powerdevil` active so it emits `SessionManagement.aboutToSuspend` (which triggers `clearPassword` on the lock screen before suspend).
4. **`org.kde.KWin.ScreenShot2` permission**: the Nix package already installs `$out/share/applications/org.nakar.nakar.desktop` with `Exec=${program}/bin/nakar` and `X-KDE-DBUS-Restricted-Interfaces=org.kde.KWin.ScreenShot2`.
