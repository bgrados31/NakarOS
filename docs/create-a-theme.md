# Creating a theme for NakarOS

A guide for humans and AI agents. **A new theme never modifies `base/` or another theme.** If a piece of data
or an action is missing, add it to the base as a separate change with its own test so every theme benefits.

## Getting started

    nakar theme new forest   "Forest"        # creates ~/.local/share/nakar/themes/forest, ready to run
    nakar theme test forest                  # opens it in an isolated desktop and saves screenshots
    nakar theme use forest                    # activates it for real

When working inside the NakarOS source tree, `scripts/nakar-theme` does the same thing. The template includes a bottom dock with the launcher button, open
windows, computer status, and clock; a zero-height bar (hidden); and two sample widgets (a clock and
`widgets/Welcome/`). **When you add your own bar, remove duplicates from `widgets` and the dock**: one clock is enough.

Themes are customized piece by piece:

| What you want to change | Where |
|---|---|
| Colors, font, corner radius | `theme.json`: `colors`, `font`, `radius` |
| Bar and dock placement | `theme.json`: `layout`. Size 0 hides them |
| Custom bar, dock, launcher, switcher, overview, some panels, or something moving over the wallpaper | A QML file in your theme, referenced in `views` (`bar`, `dock`, `launcher`, `switcher`, `overview`, `panels`, `scene`). Start by copying from `base/neutral/` |
| Wallpaper | `theme.json`: `wallpaper`, an image inside the theme folder |
| Add a widget | `theme.json`: `widgets` |
| Nako's home and lines (the mascot) | `theme.json`: `mascot` |
| How Gallery, Player, and other apps look | `theme.json`: `apps` |
| The entire desktop | Your own `shell.qml`, referenced in `entry`. Replaces everything else |

Before reaching for `entry`, try views and widgets first so your theme continues receiving improvements from the base.

### Without writing code

Settings › Themes and widgets › "Create a theme" builds a new theme from an existing one—colors, wallpaper, font, windows, and Nako—with live preview.
It runs the same commands below, which an agent can use as well:

    nakar desktop themes create tide "My theme"             # links to the built-in theme's views, so it inherits updates
    nakar desktop themes colors ~/photo.jpg                # extracts the dominant colors
    echo '{"accent": "#7a4dff"}' | nakar desktop themes edit my-theme     # regenerates light and dark palettes, always legible
    nakar desktop themes export my-theme ~/my-theme.nakartheme
    nakar desktop themes import ~/my-theme.nakartheme       # or a .zip: the same content
    nakar desktop themes delete my-theme                    # moves to trash

`edit` accepts `name`, `font`, `radius`, `accent`, `colors`, `windows`, `mascot` (`look`, `color`), `wallpaper` (a photo, copied
inside the theme), `dark` (`colors`, `wallpaper`), and `all` (the object returned by `read`, for reverting). Built-in themes cannot be modified. To customize a view on a derived theme,
replace its symlink with your own file.

The file only carries what the theme changed. What it took as it was from a built-in theme is listed under `parts` (`from` and `list`),
with `api: 2`, and is taken from the computer that opens it. That is how a theme with its own photo takes about 1 MB instead of 17.

Two things a theme can say about its own file, in `theme.json`:

    "pack": {"needs": "0.1.3", "without": ["docs", "tools"]}

`needs` is the oldest version of NakarOS that can draw it: the ones before say so instead of opening it halfway. `without` are the folders
that stay at home: the scripts that made the images, the notes, the tests.

To share it with everyone, see [The gallery](gallery.md).

**A theme can contain code**: only import themes from someone you trust. Imported themes are not activated until you explicitly select them.

## What `theme.json` accepts

| Key | Value |
|---|---|
| `api` | `1`. Required |
| `name` | Display name shown to the user |
| `colors` | `surface` (bar and panel background), `raised` (cards), `text`, `muted` (secondary text), `accent`, `onAccent` (text over accent), and `line` (borders). Only these seven, formatted as `#rrggbb` |
| `font`, `fonts` | Font family name, and any `.ttf` or `.otf` files bundled with the theme |
| `radius` | Corner radius, from 0 to 40 |
| `design` | Optional: the width of the screen the theme was drawn for, such as `1920`. On any other screen the `size` and `reach` of `layout` grow or shrink with it, and so do the widgets, whose places and sizes are in pixels of the drawing; the views scale what they draw by `nakar.theme.scaling(screen)`. Without it, sizes are the same everywhere |
| `layout` | `bar` and `dock`, each with `edge` (`top`, `bottom`, `left`, `right`), `size` (0 to 200; 0 hides it), and `reach` (0 to 800, see below) |
| `views` | `bar`, `dock`, `launcher`, `switcher`, `overview`, `capture`, `panels`, `scene`: a `.qml` file at the theme root. `capture` is what fills the screen while the person chooses what to capture or record, over the picture in `nakar.captureApi.frozenPath`; `Picker` of `Nakar.Panels` does all the work and lets you replace only the outline (`frame`) and the magnifier (`lens`): `themes/tide/Capture.qml` is the example. `scene` is what the theme draws over the wallpaper and under everything else (an entrance, snow): it fills the screen, takes no clicks, and should keep nothing visible while it has nothing to show |
| `panels` | `true` if the theme draws its own panels and notifications; `false` to leave them to the base; or an array if it also draws newer panels (`"letter"`, `"nook"`, `"project"`). When omitted, see [Panels and notifications](#panels-and-notifications) |
| `draws` | With the view `panels`: the ones it draws, such as `["control", "today", "notices"]`. The base draws the others. `"alerts"` also asks for the ones of the computer, see [Alerts](#alerts-of-the-computer). `"shots"` is what comes before and after a screenshot: the countdown and its thumbnail. `"recorder"` is the recorder: its controls, and what is seen while it records |
| `wallpaper` | A `.png`, `.jpg`, or `.webp` image. **`.svg` is not supported**: convert it first with `rsvg-convert` (included with "Creator tools") |
| `wallpapers` | Wallpapers offered in the picker. Videos (`.mp4` or `.webm`) are supported here too |
| `wallpaperId` | Optional: the `id` of the one in `wallpapers` that is there until the person picks another. It is how a theme starts with a video; `wallpaper` is still the image shown in the lists of themes |
| `windows` | Frame styling for all windows: see [Windows](#windows) |
| `mascot` | How Nako appears in this theme: see [The mascot](#the-mascot) |
| `moments` | What fills the screen when signing in, loading, and leaving: see [Moments](#moments) |
| `lock` | The lock screen, drawn by the theme: see [The lock screen](#the-lock-screen) |
| `widgets`, `faces`, `apps`, `dark`, `supports`, `entry` | Covered in their own sections below |

An invalid value prevents the entire theme from loading; `nakar theme review` or `nakar theme state` will tell you which one failed.
File and folder names use only letters, numbers, `-`, and `_`, with no spaces.

## Moments

A theme can fill the whole screen when the person signs in, when the desktop loads, and when they turn off the computer:

    "moments": {"enter": "Hello.qml", "reload": "Loading.qml", "leave": "Bye.qml"}

| Moment | When | How long it can last |
|---|---|---|
| `enter` | Once, right after signing in | 8 s |
| `reload` | When the person switches to this theme, or the desktop starts again | 8 s |
| `leave` | Before turning off, restarting, or signing out, no matter where it was requested | 6.5 s |

Each one is a `.qml` file at the theme root, and all are optional. They can share a file, as Tide does in `themes/tide/Moment.qml`. The view receives:

    Item {
        required property var nakar
        property string kind         // "enter", "reload", or "leave"
        property string what         // when leaving: "shutdown", "reboot", or "logout"
        property bool ready          // when entering or loading: the desktop is already there behind
        readonly property int fade: 260     // optional: milliseconds it takes to clear afterwards, 1000 at most
        signal done()                // you have finished
    }

The desktop is covered with `surface` before the view is seen, and it clears afterwards. To do it your way (a circle that closes, a door), add:

        readonly property bool curtain: true
        property bool covered: false        // yours: nothing is seen behind any more, so the desktop can change
        property bool closing: false        // you are told: uncover it, in the milliseconds of `fade`

Emit `done()` as soon as you are finished: when leaving, the computer turns off right then; otherwise, the desktop appears. Any key or click skips
it. If the view fails or takes too long, everything continues as if it did not exist, so do not leave anything important for it to do.
Only the first screen draws the view; the others are covered with `surface`.

The person can turn off each moment in Settings › Themes, inside the theme. While you work on it:

    nakar desktop moment leave                       # see it, without turning anything off
    nakar desktop themes moment my-theme leave off   # turn it off (or `on`)

Keep them short: nobody wants to wait for the computer. One or two seconds is enough.

### While the computer starts and turns off

Before the desktop exists there is no QML. There, a theme describes pictures instead of writing code: `boot` is seen while the computer
starts, once the disk is open, and `off` continues after `leave` until the computer goes dark:

    "moments": {
      "boot": {"color": "#0f1923", "hold": 2, "layers": [
        {"image": "start/background.jpg", "fit": "cover"},
        {"frames": ["start/1.png", "start/2.png", "start/3.png"], "y": 0.4, "play": 0.8, "repeat": true},
        {"pick": ["start/map-a.jpg", "start/map-b.jpg"], "fit": "cover", "at": 1.5, "fade": 0.25}
      ]},
      "off": {"layers": [{"image": "start/bye.jpg", "fit": "cover"}]}
    }

| Key | What it is |
|---|---|
| `color` | Background, `#rrggbb`. Black if missing |
| `hold` | Seconds the desktop may wait for the scene to finish: 0 to 4 |
| `layers` | From back to front, 40 at most. Each one has `image`, `pick` (one at random; lists of the same length choose the same position), or `frames` (one after another) |
| `from` | `"leave"`, only in `off`: what the `leave` view was showing when it emitted `done()`, so that it goes on. With `image`, that one until there is one |
| `fit` | `cover` fills the screen; `none`, the default, keeps the size drawn for a 1080-line screen |
| `x`, `y` | Where the center goes, from 0 to 1 |
| `at`, `until`, `fade` | Seconds: when it appears, when it goes, and how long it takes to appear |
| `play`, `repeat` | How long all the `frames` take, and whether they start again |
| `zoom` | Size it starts from while it appears, such as `1.5` |

The system decodes and saves every picture again before using it, and never touches the startup files: if anything is wrong, the usual NakarOS
screen appears. Changes show the next time the computer starts.

## The lock screen

A theme can draw the lock screen, in one style or in several:

    "lock": {"view": "Lock.qml", "choices": [
      {"id": "calm", "name": "Calm", "about": "The clock alone", "picture": "lock/calm.webp"},
      {"id": "full", "name": "Full"}
    ]}

They appear in the Themes app next to the other lock screens, and the first one is used until the person picks another. The view runs in the
program that locks the computer, not in the desktop: there is no `nakar` there, only `lock`, and it cannot reach anything else.

    Item {
        required property var lock
        readonly property int farewell: 300   // yours, optional: milliseconds to say goodbye once unlocked, 1000 at most
        property bool failed: false           // yours, optional: `true` hands the screen over to NakarOS's own
    }

**The password never goes through the view.** NakarOS receives what is typed; you only know how many characters there are. If the view does not
load, or says `failed`, the lock of NakarOS appears in its place, so the person can always come back in.

| `lock.…` | What it is |
|---|---|
| `place` | `"lock"` or `"login"` |
| `choice` | The `id` of the style |
| `text("Wrong password")` | The text in the person's language: the ones in `languages/` with the note `lock`, `{"Wrong password": {"lock": "Contraseña incorrecta"}}` |
| `person`, `picture`, `host`, `people` | Who, their portrait (may be empty), the name of the computer, and how many people there are |
| `now`, `since`, `twelve` | The time, when it was locked, and whether it is read in 12 hours |
| `typed`, `checking`, `ready`, `wrong`, `said` | Characters typed; whether it is being checked; whether it can be entered without a password; whether the last one was wrong; what the system says |
| `caps`, `keyboard`, `keyboardName`, `keyboards` | Caps Lock, the layout in use and how many there are |
| `finger`, `touching` | Whether a fingerprint can be used, and whether a finger is on the reader right now (to animate the reading) |
| `battery`, `music` | `{level, charging}` and `{title, artist, playing, progress, canPrevious, canNext}`, or `null` |
| `session`, `canSleep`, `canRestart`, `canOff` | The kind of desktop, when signing in, and what the computer allows |
| `quality`, `animated` | What the person asked for: respect them, as in any view |
| `enter()`, `clear()`, `focus()` | Send what is typed, erase it, and take the keyboard back after a click of yours |
| `nextPerson()`, `nextSession()`, `nextKeyboard()`, `screenKeyboard()` | The next one of each, and the keyboard on the screen |
| `sleep()`, `restart()`, `off()`, `previous()`, `toggle()`, `next()` | The computer and the music. Ask twice before turning anything off |
| `refused(finger)`, `granted()` | Signals: it was not right, and it was |

**It can also be used for signing in**, with the same view. That screen belongs to everybody, so it takes a person who asks for it (Themes app ›
the lock screen › "Also when signing in", or `nakar desktop login-face on`) and an administrator's password. NakarOS then keeps a copy of the
view, the folder `lock/`, and `fonts`, up to 96 MB: put everything it needs there, and nothing else. Changing the theme does not change the copy
until it is asked for again. There is no music there.

To see it without locking anything, `tests/base/steps/lock-drawn.sh` opens it in KDE's and SDDM's own programs, in test mode.

## Panels and notifications

The Control Center, today, session, clipboard, emojis, capture, wallpaper picker, window menu, and popup notifications
must appear somewhere. **If the theme does not draw them, the base renders them** using the theme's colors, font, and corner radius. Usually
it is best to leave it that way: your bar only needs buttons to open them.

    MouseArea { anchors.fill: parent; onClicked: nakar.show("control") }     // or "today", "session", "clipboard"…

A theme can render panels itself—like `themes/tide/Islands.qml`, where the bar expands into the panel. A theme is assumed to draw them if its bar
defines `reach`; setting `"panels": true` or `false` makes it explicit. Panels added later to NakarOS (`letter`, messages in a bottle, `nook`, Nako's beach, and `project`, sharing the picture with another screen)
continue to be rendered by the base until the theme opts in with `"panels": ["letter", "nook"]`, so older themes never lose new features. When drawing panels yourself, the view must:

1. watch `nakar.panel` and display whichever panel is active—all of them, since an unhandled panel means a dead button;
2. display `nakar.notices.fresh` at `nakar.notices.position`, setting `nakar.notices.held = true` while hovered;
3. declare `property Region hit` for clickable areas and set `nakar.panel = ""` on outside clicks;
4. declare `readonly property bool keys: nakar.panel !== ""` so typing and Escape work.

A theme that only wants to draw **some** of them, however its bar is, declares the view `panels` and says which ones:

    "views": {"panels": "Panels.qml"}, "draws": ["control", "today", "notices"], "panels": false

The base keeps drawing the others. That view is loaded once and is not inside any window: it opens its own (`PanelWindow`) when `nakar.panel` is one of
its panels, or when `nakar.notices.fresh` has something if it draws `"notices"`. Its window closes with a click outside and with Escape, and takes the keyboard only while
it is open (`WlrLayershell.keyboardFocus`). `nakar.panelPage` says which page was asked for (`wifi`, `bluetooth`, `sound`, `display`), and the theme may have
pages of its own. If the view fails, the base draws everything again.

### Alerts of the computer

With `"alerts"` in `draws`, NakarOS tells the theme what happens to the computer, one thing at a time, and stops showing its own battery notices. The view draws
`nakar.alerts.current` while it is not `null`:

| Key | What it is |
|---|---|
| `id`, `kind` | A new number for each one, and what happened: `plugged`, `unplugged`, `full`, `low`, `lower`, `critical`, `device`, `deviceGone`, `deviceLow`, `offline`, `online`, `output`, `drive`, `driveSafe`, `driveGone`, `drivePulled`, `hot`, `disk` |
| `tone` | `good`, `info`, `warn` or `urgent` |
| `level` | From 0 to 1, for a gauge; -1 if it has none |
| `name` | The device, the network, the drive or the output, when there is one |
| `opens`, `stays` | Whether a click leads somewhere, and whether it waits for the person instead of leaving by itself |

Depending on the kind it also has `left` (seconds of battery), `stops`, `degrees`, `path`, `free`, `size`, `almost` or `wired`. The words are the theme's. `nakar.alerts.act()` is the click,
`dismiss()` moves on to the next one, and `lasts` is how many milliseconds each stays. Nothing is announced of how things already were when the session starts or the computer
wakes up.

You do not need to rebuild the panel contents. `import Nakar.Panels` provides `Control`, `Today`, `Session`, `Clipboard`, `Emojis`, `CapturePanel`, `Background`, `WindowPanel`, `Letter`, `Nook`, `Project`, and
`NoticeCard`—the exact same panels used by the base—ready to drop into your theme's chrome. See `base/PanelsSlot.qml` for a short usage example.

## Widgets

A widget is a folder named after itself: `NAME/NAME.qml` and its manifest, `widget.json`. It can live in three places:

| `use` | Location | Scope |
|---|---|---|
| `nakar:Clock` | `base/widgets/Clock/` | Built into NakarOS, available to all themes |
| `common:Note` | `~/.local/share/nakar/widgets/Note/` | User-installed, available to all their themes |
| `widgets/Next.qml` in its own `theme.json`; `theme:ID/Next` for other themes | `widgets/Next/` inside the theme folder | Owned by that theme. Other themes can use it without copying it |

Simply placing a widget in its folder registers it: it appears in the theme gallery and in "Add" when arranging widgets. The user can move, resize, configure, and
hide widgets with the mouse (right-click any widget). User changes are saved per theme in `~/.config/nakar/widgets.json`; the theme itself is never modified.

In `theme.json`, `widgets` declares the default widgets: `use`, `width`, `height`, `x` (`left`, `center`, `right`), `y` (`top`, `center`, `bottom`), `dx` and `dy` (inward offset
from that edge), `margin` (defaults to 24), `above` (float above windows), and `options`.

### The manifest, `widget.json`

    {"api": 1, "name": "Note", "description": "A scrap of paper to jot something down", "icon": "docs", "width": 300, "height": 200,
     "options": [{"id": "big", "label": "Large font", "type": "toggle", "default": false}]}

`options` automatically generates the widget's settings UI: `toggle`; `choice`, with `choices: [{"id", "label"}]`; `number`, with `min`, `max`, and `step`; and `text`. Values
arrive in `options.ID`; if the user has not customized an option it arrives empty, so the `.qml` file should apply the same default as `default`. `preview.png`, if present, is its gallery thumbnail.

### Logic and face: how widgets are shared

Keep what a widget does in one file and how it looks in another. Any theme that borrows it can then supply its own face without duplicating the logic.

    // Note.qml                                        // Face.qml
    import Nakar.Widgets                               import QtQuick
    Widget {                                           import Nakar.Widgets
        front: Qt.resolvedUrl("Face.qml")              WidgetCard {
        readonly property string text: "…"                 id: root
        function save(t) { }                            Text { text: root.w.text; color: root.c.text }
    }                                                  }

`Widget` receives `nakar`, `options`, and `place`, and the face receives the whole widget as `required property var w`: `w.text`, `w.save()`, `w.nakar`, `w.options`.
`WidgetCard` provides a background styled with the theme's shape and colors (`c` holds the colors and `family` holds the font); a face can choose not to use it.
If a widget needs keyboard input, declare `readonly property bool keys: true`. One with gaps declares `property Region hit` (in pixels of the screen): clicks outside it go to
the wallpaper. One that opens something beside itself declares `property point corner`: where its top left corner is on the screen. The right button opens the menu to move or hide it, except over the parts of the widget that use that button themselves.

To restyle a widget from another source, declare it in `theme.json`. If your face fails to load, the widget's own face is used instead:

    "faces": {"nakar:Clock": "faces/Clock.qml", "theme:other/Letters": "faces/Letters.qml"}

A widget meant to be shared across themes should never hardcode colors or game artwork: read colors from `w.nakar.theme` and accept everything else via `options`.
It should look good at any reasonable size, in both light and dark modes, and use zero CPU while its displayed content is unchanged.

    nakar desktop widgets list                                # lists the catalog and each theme's widgets
    nakar desktop widgets put forest nakar:Clock '{"x": "right", "options": {"date": false}}'
    nakar desktop widgets remove forest nakar:Clock          # reverts to the theme's default
    nakar desktop widgets restore forest                      # resets all widgets for the theme

## The mascot

Nako, a little crab, lives in the bar and occasionally strolls across the desktop. What it does and knows comes from the base; the theme gives it its home and personality:

    "mascot": {
      "look": "pixel",
      "color": "#6fd9cd",
      "phrases": {
        "call": ["What do you want?", "Make it quick, I'm on watch"],
        "joke": ["What does a crab do on the castle wall?|Keep watch sideways"]
      }
    }

| Key | Value |
|---|---|
| `look` | `soft` or `pixel`. The user can override this in Settings |
| `color` | `theme` (the accent color—recommended so it adapts between day and night), `coral`, `pearl`, `mint`, `lilac`, `honey`, or `#rrggbb` |
| `phrases` | Per-moment arrays that override the built-in lines. All moments and placeholders (`%1`) are listed in `base/Phrases.qml`. Jokes have two parts separated by `\|` |

| `bubble` | Colours of its bubble on the desktop, if they are not those of the theme: `raised` (the paper), `text`, `muted`, `accent`, `onAccent`, in `#rrggbb` |
| `without` | Things it does on its own that do not fit this theme: `wave`, `beach`, `fishing`, `treasure`, `castle`, `holidays`, `globe`… (`pranks` in `base/Mascot.qml`); `burrow`, going far under the sand: it runs instead |
| `view`, `figures` | Another figure instead of Nako: see [Another figure](#another-figure) |

`phrases` are translated like the other texts of the theme (`languages/es.json`).

A theme cannot change Nako's permissions or chattiness—the user controls those in Settings › Mascot.

If the theme draws its own bar, leave room for Nako. Otherwise, Nako walks on and off from the edge of the screen. Ideally, the bar has an expandable
island like Tide's: Nako rests there in miniature and expands with the island when speaking.

    import Nakar.Nako
    Rectangle {
        width: nako.open ? nako.wide : 200; height: nako.open ? nako.high : 40
        Scene { id: nako; anchors.fill: parent; nakar: root.nakar; tall: 40; restX: 8 }     // `room` is the width occupied while resting
    }

The view must grant keyboard focus while `nako.writing`: `property var keys: nako.writing ? "yes" : false`. If the bar cannot expand, `Nest` gives
Nako a resting spot and it hops down to the desktop to talk:

    Nest { nakar: root.nakar; size: 36 }      // `room` is the width occupied; `here` is true when home

### Another figure

A theme can draw its own mascot. What it does, says and knows is still the head of the desktop; the theme only draws the body:

    "mascot": {
      "view": "Pet.qml",
      "figures": [{"id": "cat", "name": "Cat"}, {"id": "owl", "name": "Owl"}]
    }

`view` is a `.qml` at the theme root. It fills the place Nako would take, with its feet at the bottom middle, and receives:

    Item {
        required property var nakar
        required property var rig            // what moves it
        readonly property bool signs: true  // optional: it also draws the symbols beside its head; otherwise ours are shown
    }

| `rig.` | What it says |
|---|---|
| `size`, `facing` (1 or -1), `gaze` | How tall it is, which way it goes, where the pointer or whoever talks to it is |
| `mood` | `normal`, `happy`, `sad`, `angry`, `surprise`, `asleep`, `thinking`, `dizzy`, `inlove`, `joy`, `wink` |
| `pace` (0, 1, 2), `phase`, `speed` | Still, walking or running; `phase` grows by one with each step, and `speed` is in pixels per second |
| `aloft`, `held`, `buried`, `digging`, `tunnel` | In the air, in the person's hand, under the floor, going in or out of it, moving underneath |
| `talking`, `mouthOpen`, `chatter` | It speaks; how open its mouth is, from 0 to 100 (-1 if not known), or a made-up value from 0 to 1 |
| `wear`, `working`, `nested`, `still`, `live` | What it should wear or hold, whether it is busy for the person, whether it rests in the bar, without motion, in sight |

And it tells what happens with signals: `began(gesture)` and `done(gesture)` (the list is `lengths` in `components/Nakar/Nako/Nako.qml`), `signed(symbol)`, `stressed(mark)`,
`bumped(force)` when it lands, `swayed(speed)` while it is carried, and `pushed(dx, dy)`. A gesture you do not know can be left out; if yours takes another time, say so as it begins, in milliseconds: `rig.lasts = 9000`, and what it says after it waits. If the view does not load, Nako comes back.

With `figures`, the person chooses one: `nakar.mascot.figures`, `figure` (the chosen `id`) and `setFigure(id)`. Its name is the mascot's, unless the person gave it another. The figure is seen
while the person leaves the style of the mascot in “Match theme”. In a view of your own, `Body` is the mascot whoever draws it, with the same properties as `Nako`.

Its home does not have to be in the bar: set `nakar.mascot.nest` to an item with `property real feet`, how high its feet are over the floor, and it goes out from there and comes back walking.
`nakar.mascot.prefer({outings: "never"})` changes what is in Settings › Mascot, for a page of your own.

`nakar.mascot` exposes `summon()`, `home()`, `ask(text)`, `out`, and `mood`. To draw Nako elsewhere (a widget or an app), use
the `Nako` component with `mood`, `play(gesture)`, `sign(symbol)`, `wear`, and `tone`; see its header for details. In phrases, `*text*` renders bold in the theme color.

**The tour**: on first login, Nako spotlights each area of the desktop and explains it. The bar, dock, and launcher views tell Nako
where each element is via `places`, mapping names to items:

    readonly property var places: ({center: clock, control: right})        // bar: center, control · dock: bar, launcher · launcher: sheet

Anything omitted is highlighted using the view's entire strip. A theme with a custom `entry` skips the tour and opens the Welcome window instead.

## Apps

By default, apps inherit `colors`, `font`, and `radius` from the theme. To fine-tune them, `theme.json` accepts an optional `apps` block:

    "apps": {"shape": "angular", "font": "Barlow", "fontTitle": "Bebas Neue", "fontNarrow": "Barlow Condensed",
             "mark": "M2 4 L12 20 L22 4 Z", "colors": {"teal": "#0c7f7a", "danger": "#c02a2a"}}

`face` selects the app design: `nacre` (NakarOS's native design) or `tactical` (for angular themes). When omitted,
`shape` decides. Each face is a subfolder inside the app; functionality is identical in both.
`shape` is `angular` (chamfers and diamonds) or `round`. `mark` is the emblem, an SVG path on a 24 × 24 viewBox.
`colors` accepts any color key from `components/Nakar/Parts/Theme.qml`, always as `#rrggbb`.
`each` gives one app its own shades, on top of `colors`, by the name of its folder in `apps/`: `"each": {"store": {"colors": {"nav": "#111b26"}}}`.
`glow` and `streak` tint the light at the foot of a page and the slanted beams across it, in the angular face.
If your desktop draws a card of the person (a rank, a portrait), the apps can show it too: `nakar.theme.crest({picture, color, portrait: {picture, x, y, side}})`,
every part optional, with `x`, `y` and `side` in widths of the picture. Say it again whenever it changes; it is not kept between sessions.
`fileActions` adds entries to the context menu of Files: `{"label": "Use as avatar", "kinds": ["image"], "icon": "image",
"run": ["%t/avatar.sh", "%f"]}`. `%t` is the theme folder, `%f` is the file path, and omitting `kinds` shows it for all files.
Switching themes never requires modifying any app.

## Windows

`windows` styles the frame of **every** window, including third-party apps. Every key is optional:

    "windows": {"radius": [0, 18, 0, 18], "border": {"width": 1.5, "color": "accent", "inactive": "line"}, "shadow": 0.6,
                "title": {"height": 38, "align": "left"}, "buttons": 0}

| Key | Value |
|---|---|
| `radius` | Corner curve from 0 to 40, or four numbers clockwise starting from top-left. Defaults to the theme's `radius`, capped at 20 |
| `border` | `width` from 0 to 4; `color` for the active window and `inactive` for others: `#rrggbb` or `accent`, `line`, `text`, `muted`. `color` can also be a list of 2 to 8: a gradient, that goes around once every `turn` seconds (1 to 600; without it, it stays) |
| `shadow` | Shadow strength: 0 none, 1 normal, 2 double |
| `title` | `height` from 34 to 56, and `align`, `center` or `left`; `color`, `inactive` and `text`, its colors (`color` and `text` go together; without them, those of the program). Applies only to apps without their own title bar |
| `buttons` | Corner radius for title bar button backgrounds, from 0 to 15 |
| `glass` | How the screen blurs what is behind see-through windows and views: `blur` from 1 to 15, `noise` from 0 to 14, `saturation` from 0 to 200 (100, the colors as they are). Without it, as KWin does or as the person chose |
| `glow` | Light around the active window: `range` from 1 to 50 and `colors`, from 1 to 8 `#rrggbb` or `#rrggbbaa`; `inactive`, the color of the other windows'. `inside` (`range` up to 80, `colors`), the one that falls inwards |
| `current` | Energy that runs along the edge of the active window: `color`, `hot` (its core), `count` from 1 to 4, `length` (how much of the edge each one takes, 0.02 to 1), `swing` (how far it strays, 0 to 12) and `lap`, seconds per lap |
| `corners` | The four corners of the active window, marked: `color`, `length`, `width` and `out`, the distance to the window |

    "border": {"width": 2, "color": ["#12324a", "#4fd8ff", "#12324a"], "turn": 9}, "glow": {"range": 22, "colors": ["#4fd8ff33"]},
    "current": {"color": "#4fd8ff", "hot": "#ffffff", "count": 2, "length": 0.24, "swing": 5, "lap": 11}, "corners": {"color": "#e8f4f8", "out": 6}

The gradient, `glow`, `current` and `corners` are drawn by the graphics card (`windows/light.cpp`), only in a band around the window in front, 60 times a second
in `complete` quality and 30 in `balanced`. They hold still in `light`, without animations, on power saver or low battery, and when nobody is there; behind a
full-screen window, nothing is drawn. When a window comes to the front, its frame is drawn from the corners. Maximized windows have none.

Without them, frames are rendered once and cached, so they have zero ongoing cost. Diagonal chamfers are not possible here: KWin only clips rounded corners.

## Terminal

`terminal` gives the terminal of NakarOS the colours of the theme, at once in the windows already open, and Konsole's too. Without it, it has its own.

    "terminal": {"background": "#0b0f14", "text": "#ece8e1", "cursor": "#ff4655", "image": "terminal/night.png", "strength": 0.3,
                 "colors": ["#1f2326", "#ff4655", …]}

`colors` are the sixteen of any terminal: black, red, green, yellow, blue, magenta, cyan and white, and then the same ones, brighter. `image` is a picture of the
theme behind the text, cropped to fill the window, and `strength` how much of it is seen, from 0 to 1. The prompt and the greeting use only those colours, so they
change with them. A person who asked for light paper keeps it. In Konsole, whoever chose another profile, or made one called «NakarOS», keeps theirs.

## Cursor

`cursor` is a folder of the theme with a pointer in the usual format of Linux: an `index.theme` and a folder `cursors/`.

    "cursor": "cursor"

The person wears it on choosing the theme, unless they had picked one other than ours, and with another theme the one from before comes back. They can change it whenever they want in Settings.
In `index.theme`, `Name` is what they read there, and `Inherits=breeze_cursors` covers the shapes yours does not have.

## Screensaver

`saver` is a view at the theme root that fills every screen while nobody is at the computer: `"saver": "Saver.qml"`. It receives `nakar` and `main` (`true` on the first screen).

It neither locks nor turns off anything. It comes up after two minutes and only while the person keeps the computer awake, since otherwise the screen soon turns off by itself; they can ask for it always.
It does not come up over a video, a full-screen window or a recording, and goes away with any key, press or movement. Meanwhile the brightness does not go over 20 %.
Everything still in it burns the screen: move what is there, and change it now and then. The settings are in `nakar.saver`, for the theme to offer them where it likes:
If it can show several things, `saverChoices` lists them, and people pick one in Settings › Appearance and in the Themes app. The first is the one seen until then:

    "saverChoices": [{"id": "maps", "name": "Maps", "about": "The places of the game", "picture": "saver/maps.jpg"}]

Your view finds the chosen one in `nakar.theme.kept.saver?.show`. `nakar.saver` also has `choices`, `choice` and `choose(id)`.
`on`, `always`, `wait` (seconds), `light` (0 to 1; 0 leaves the brightness alone), `set({wait: 300})`, `start(true)` to see it at once, and `showing`.

## Sounds

`sounds` gives each sound a file of the theme (`ogg`, `wav` or `flac`), and `soundVolume`, from 0 to 1, how loud they are until the person changes it (0.5).

    "sounds": {"notice": "sounds/notice.ogg", "click": "sounds/click.ogg", "open": "sounds/open.ogg"},
    "soundVolume": 0.45

The names NakarOS already plays take the place of ours, where ours would play and with the same rules: `notice`, `message`, `done`, `error`, `alarm`, `timer`, `step`
and the ones of the mascot, `nako-…` (`base/sounds/`). Any other name is of the theme: its views play it with `nakar.sound.play("click")`.
At night all of them are lower, as ours are. Keep them short and quiet, and never play one just because the pointer goes over something.

## Light and dark

`dark` overrides any properties for night mode: `colors`, `wallpaper`, and `apps.colors`. Anything omitted stays the same. Without `dark`, the theme
looks identical at all hours. The user switches modes with `nakar mode light|dark|auto` or from the Control Center.

## Texts and languages

What your theme says is written in English in the code, through `nakar.theme.text("Find a match")`, and its other languages travel
with it: `languages/es.json`, `languages/fr.json`… inside the theme, with the same shape as [those of NakarOS](languages.md):

    {"Find a match": "Buscar partida", "Open": {"": "Abrir", "schedule": "Abierto"}}

A word with two meanings carries a note: `text("Open", "schedule")`. With data, `text("%1 windows").arg(n)`. What the theme does not
translate is looked for among the texts of NakarOS, and stays in English if it is not there. The names of `wallpapers` go through it too,
and what each `widget.json` says.

## Wallpaper

`wallpaper` is the theme's default wallpaper, and `wallpapers` lists choices for the picker: `{"id", "name", "day", "night"}`. Videos
(`.mp4`, `.webm`) are supported with a matching `.jpg` still alongside them. Omitting `night` uses the same asset all day.
The user can set a custom image or video with `nakar background FILE` or from Gallery. `nakar background theme` restores the theme's wallpaper.

## What a view or widget receives

A view declares `required property var nakar`. A `Widget` receives it automatically; a standalone widget also declares `required property var options`.

- `nakar.theme`: `colors`, `font`, `radius`, `night`, `supports`, `supportsPref(key)`, `asset("image.png")` for files inside the theme, `scaling(screen)` when the theme declares `design` (1 otherwise). What the theme has to remember
  from one session to the next goes in `kept`: `keep("favorites", [...])` writes it and `kept.favorites` reads it; each theme has its own
- `nakar.prefs`: live Settings preferences (`bar`, `dock`, `desktop`, `appearance`, `notifications`, `level`, `animations`, `fontScale`, `transparency`, `rotateEnabled`). In `theme.json`, `"supports": [...]` declares which preferences the theme honors so Settings hides unsupported ones
- `nakar.windows`: `list` (each with `row`, `app`, `title`, `icon`, `active`, `minimized`, `waiting`, `uuid`, `pid`, `desktops`, `allDesktops`), `mru`, `toggle(row)`,
  `activate(row)`, `activateUuid(uuid)`, `minimize(row)`, `close(row)`, `closeUuid(uuid)`, `moveToDesktop(row, id)`, `arrange("left")` and other positions, `overview()`, `showDesktop()`, `activeTitle`, `activeIcon`.
  `weigh()` measures how much memory each window's program takes, and leaves it in `memory`: `{pid: bytes}`.
  `thumb` is a component that previews a window (pass `uuid` and `nakar`; uses live PipeWire or on-demand capture, with zero idle cost)
- `nakar.closings`: the windows that close, for a theme that wants to tell it. `watch(this, true)` begins and `watch(this, false)` ends (also in `Component.onDestruction`); meanwhile, the signal `closed(window)` brings
  `{app, title, screen, hidden, crashed, ahead}`: `hidden`, it was minimized or on another desktop; `crashed`, its program fell or was killed; `ahead`, the apps of the windows used after it. The dialogs of an app do not count
- `nakar.projection`: sharing the picture with a projector or a second screen (Super+P opens the panel `project`; again, it calls `step(1)`). `modes` (`pc`, `mirror`, `extend`, `second`), `mode` (the one there is; empty until it is known), `main` and `others`
  (`name`, `label`, `on`, `own`: it is a laptop's), `alone`, `index` (the one about to be chosen), `usable(i)`, `step(d)`, `choose(i)`, `busy` (the one being put) and `error`
- `nakar.terminal`: a small terminal for a theme that draws the panel `terminal` (`draws`); Super+X opens it, and without such a theme, the person's real terminal. `run(line)`, `stop()` (Ctrl+C; the second time, it has to), `clear()`, `busy`, `folder` and `place` (the same, with `~`),
  `lines` (`kind`: `asked`, `said`, `wrong` or `note`, and `text`), `history`, `complete(text, (from, ways) => …)`, `open(line)` (in the real one; without a line, only that) and the signal `ended(code)`. What needs a whole screen or a password opens there by itself
- `nakar.desktops`: `list` (`id`, `name`, `position`, `current`, `count`), `current`, `count`, `switchTo(id)`, `create(name)`, `remove(id)`, `rename(id, name)`, `moveWindow(row, id)`
- `nakar.apps`: `all`, `pinned`, `frequent`, `search(text)`, `launch(app)` (`execute(action)` runs one of its `actions`, and `used(id)` counts it as used), `visit(id)` (goes to its last used window), `usual("browser", app => …)` (the one the person chose for something: also `terminal`, `mail`, `music`…; `null` if there is none), for the ones that stay running without a window (`nakar.system.tray`), `resident(item)` says which one it is (`{app, name}`) and `approach(item)` goes to it (`Resident`, from `Nakar.Panels`, is its button), `pin(id)`, `unpin(id)`, `movePin(id, place)`, `quit(id)` (closes its windows; `quit(id, true)` ends it without asking, and the person must know). A launcher can let the person put
  apps away: `hide(id, true)` and `hidden`, the list of their IDs; it is the launcher that leaves them out. `nakar image color ICON` prints the main color of an icon, by its name or its file. For the
  dock, `dock` is the ordered list of app IDs and `info(id)` returns `{id, app, name, icon, pinned, windows, active, waiting, opening}` for each (`opening`: it was asked for and its window is not here yet; an app that is not pinned joins `dock` from that moment); `windows` contains
  entries from `nakar.windows.list`. Using `Repeater { model: ScriptModel { values: nakar.apps.dock } }` (from `Quickshell`) updates only changed delegates
- `nakar.appSound`: the sound of each app, by the same IDs: `playing(id)`, `volume(id)`, `muted(id)`, `setVolume(id, v)`, `setMuted(id, on)`. What the app plays later follows what was chosen
- `nakar.finder`: the launcher search engine. Write to `text` and read `results`; `open(result)`, `reveal(result)`, `recent`
- `nakar.trash`: `count`, `open()`, `empty()` (for good: ask the person first), `folder`, and the signals `thrown()` and `emptied()`
- `nakar.versions`: NakarOS itself: `current`, and `now` with what there is to install (`state` is `available`, `ready`…, and `to` its number)
- `nakar.captureApi`: `folder`, where screenshots are kept, and `pickColor()`, which lets the person pick a colour of the screen and copies it.
  For the view `capture`: `target` (`zone`, `window`, `screen`), `video`, `aim(target, video)`, `delay`, `cycleDelay()`, `lastZone`, `recordAudio`, `recordMic`, `micReady`; it ends with `commitZone(x, y, w, h, screen, frozenScale)`,
  `commitWindow(uuid)`, `commitScreen(name)` or `cancel()`. For `"shots"`: `countdown` (seconds left; its window needs the keyboard so that Escape calls `cancel()`) and `toast`, `null` or `{kind, path, width, height, saved, copied, msg}` with `kind`
  `image`, `video` or `error`: `copyToast()`, `saveToast()`, `annotateToast()`, `dismissToast()`, and `pauseToast()` and `resumeToast()` while the pointer is over it.
  For `"recorder"`: `recording`, `recordPath` (empty until the first frame), `recordPaused`, `recordSeconds`, `stopRecording()`, `pauseRecording()`. `offering` is `true` when the person asked for it and nothing has been chosen yet: begin with `start("record", 0, false)` (an area),
  `start("record-window", 0, false)` or `start("record-screen", 0, true)`, or set it to `false` to close. `lead`: seconds between choosing and recording (`soon` is not `null` meanwhile, and `countdown` goes down). `controls`: `{y, height}` of the window with the buttons, to leave it out of the video
- `nakar.system`: the computer. See [its own table](#the-computer-nakarsystem)
- `nakar.sky`: current weather, if the user has selected a city. `placed`, `present`, `now` (`degrees`, `sensation`, `sky`, `night`, `wind`, `humidity`, `rain`, `hours`, `days`, `place`; and `dew`, `cover` (of clouds, %), `falling` (mm), `pressure` (hPa), `from` (where the wind comes from, degrees), `gusts`, `visibility` (metres), `uv`, `uvMax`, `sunrise` and `sunset` (minutes of the day), any of them `null` if unknown),
  `icon(sky, night)`, `word(sky, night)`, `hour(h)`, `find(text, list => …)`, `choose(place)`, `forget()`, `look()` (ask if it is old), `refresh()` (the person wants it now) and `busy` while it asks. `sky` is `clear`, `lights`, `clouds`, `fog`, `rain`, `snow`, or `storm`
- `nakar.notices`: `list`, `fresh` (popups), `count`, `unseen`, `quiet`, `position` (`topLeft`, `topCenter`, `topRight`, `bottomLeft`, `bottomRight`), `atOnce` (how many pop up, 3; bind it), `held`, `open(id)`,
  `act(id, action)`, `answer(id, text)`, `dismiss(id)`, `hide(id)`, `clear()`, `seen()`, `setQuiet(on)`, `quietFor(minutes)`, `quietTomorrow()` with `until` (when it ends, in milliseconds; 0 if it does not), `silence(appId, on)` with `silent` (the apps that do not pop up). Each notification has `id`, `app`, `title`, `body`, `icon`, `image`, `time` (milliseconds),
  `urgent`, `ms` (how long it pops up; 0, until it is answered), `actions` (`{id, text}`), `reply` (supports inline reply), `main` (it said what a click does), `own` (sent by the desktop itself), and `old` (from before a restart: it can only be read and dismissed).
  A click is `open(id)`: what the notification asks for or, if it did not say, the window of its app, which starts if it was closed. `opens(notice)` tells whether a click does anything. While `held` is true none of them goes away; afterwards each has the time it had left
- `nakar.agenda`: the person's events and the public holidays of their country, worked out without the Internet. `on(date)` gives the events of a day (`id`, `date` as `"2026-10-11"`, `time` as `"14:30"` or `""` for all day, `title`, `remind`: minutes before, -1 for never, `repeat`: `""`, `week`, `month` or `year`),
  and `events` all of them. `save(event)` adds or changes one and gives its `id` (`""` if something is missing), `remove(id)`; the reminders pop up by themselves. `holiday(date)` is the name of a holiday or `""`, `holidays(year, month)` those of a month (`{date, name}`; January is 0). The country is the one of the time zone: `place` (`"CO"`, or `""`),
  `local`, `countries` (`{code, name}`), `country` (what was chosen: `auto`, a code or `none`) and `choose(code)`. `key(date)` and `day(key)` go from a date to its text and back
- `nakar.sound`: the sounds of the theme. `play(name)`; `play(name, 90)` for something that repeats while it moves, at most once every 90 ms. `present` (the theme brings some), `on` and `setOn(on)` (the person does not want
  the ones of the interface; the notifications have their own switch), `volume` and `setVolume(v)`. If the theme has a menu for the sound, that is the place for them
- `nakar.mode`: `chosen`, `dark`, `set("dark")`, `toggle()`, `hours(night, day)`
- `nakar.wallpaper`: `file`, `still` (static frame, for blurred glass effects), `list`, `set("theme:ID")`, `fog(veil)` for readable contrast over the wallpaper
- `nakar.fillings`: by screen name, the window that fills it, or `null`: `{uuid, title, icon, row, active, color, ink, line, titled}`. `color` is the one of its upper edge, `ink` the one letters are read with on it, and `line` a picture
  of that edge, one pixel high, when it changes from one side to the other (a sidebar, a gradient): stretched over the bar, it goes on upward.
  A bar whose theme says `"bar.blend"` in `supports` gets thinner with such a window (`slim`), and can continue it: its window (`QsWindow.window`) says `blended` and `filling`. With `"bar.titles"` too, the bar carries the
  title and the buttons of that window, which stops drawing its own, and it must draw them when `titled`: `nakar.windows.minimize(row)`, `toggleMaximized(row)`, `close(row)` and `menu(uuid)`. Programs that bring their own bar (browsers) are not `titled`.
  `themes/tide/Islands.qml` is the example. With `"dock.yields"`, the dock leaves all the room to the window and comes back when the pointer reaches the edge; the theme has nothing to do. Without them, everything stays as it was
- `nakar.captureApi`: screenshots. `start(mode)` opens the picker: `zone`, `window`, `screen`, `free` (drawn by hand), `text` (copies the text there is) or, to record, `record`, `record-window` and `record-screen`. `target` is the mode without
  the `record`, `area` says that something is going to be marked, and `later(seconds)` waits and comes back. What was taken is in `toast` (`kind`, `path`, `saved`, `copied`, `msg`), with `copyToast()`, `saveToast()`,
  `annotateToast()`, `readToast()` (its text) and `deleteToast()`. The person's preferences: `autosave` and `careful`, changed with `prefer({…})`
- `nakar.panel`: currently open panel (`control`, `today`, `window`, `clipboard`, `emojis`, `capture`, `session`, `background`, `letter`, `nook`, `project`, `terminal`).
  `nakar.show(name, page)` toggles it
- `nakar.paste(id)` pastes something from the clipboard history where the person was, and `nakar.insertText("🙂")` writes a character there: the panel closes first.
  With `insertText(character, true)` it stays open, and its window must let go of the keyboard while `nakar.inserting` is true
- For the view `switcher`: `nakar.switcherList` (the windows, the latest first), `switcherIndex` (the chosen one), `commitSwitcher()`, `cancelSwitcher()` and `closeSwitcherItem(uuid)`.
  The base takes care of the keys: Tab and the arrows, Enter, Escape, Delete, and **1 to 9 go straight to that window**, so it helps to show the number on each one. A view with
  several rows says how many windows fit in one with `Binding { target: nakar; property: "switcherAcross"; value: 4 }`, and the up and down arrows go from row to row
- `nakar.quality`: `complete`, `balanced`, or `light`, depending on GPU capability. In `light`, disable effects and animations
- `nakar.effort`: `resting` is true with the power saver, a low battery, nobody at the computer, or a full-screen window. Hold decorative motion meanwhile;
  `hidden(screen)` tells whether a window covers the whole wallpaper
- `nakar.clock.date`, `nakar.launcherOpen`, `nakar.toggleLauncher()`, `nakar.capture("zone")`
- `LocalTime` from `Nakar.Parts`: `LocalTime.time(nakar.clock.date)` writes the time the way the person chose (12 or 24 hours), `LocalTime.bare(…)` the same without "p. m." for big clocks, and `LocalTime.firstDay` is the first day of the week. Never write "h:mm" by hand

### The computer: `nakar.system`

Always check `present`: not every computer has every device. Levels range from 0 to 1.

| Component | Read | Actions |
|---|---|---|
| `sound` | `present`, `volume`, `muted`, `micPresent`, `micVolume`, `micMuted`, `micBusy`, `micApps` (the names of those listening), `outputs`, `inputs`, `streams` | `setVolume(v)`, `toggleMute()`, `setMic(v)`, `toggleMic()`, `pickOutput(id)`, `pickInput(id)`, `setStream(id, v)`, `muteStream(id, on)` |
| `sound.voices` (who talks in a call) | `mine`, `others` (ids of `streams`). For an app, `nakar.appSound.talking(id)` | `watch("my name", true)`, and `false` when it cannot be seen. It only listens while an app already uses the microphone |
| `brightness` | `present`, `level` | `set(v)` |
| `battery` | `present`, `level`, `charging` (plugged in), `filling` (and gaining charge, not held at its limit), `left` (seconds; 0 if unknown), `health` (against a new one; -1 if unknown), `cycles` (-1 if unknown), `canLimit`, `limit` (the percentage it stops charging at), `once` (to the top this time only), `stops` (where it stops now) | `setLimit(percent)`, `setOnce(on)` |
| `power` | `present`, `profile` (`saver`, `balanced`, `performance`), `options`, `auto` (`on`, and the profile for `ac` and for `battery`) | `set(profile)`, `setAuto(on)`, `setFor("battery", profile)` |
| `network` | `present`, `wired`, `connected`, `name`, `strength`, `hasWifi`, `wifi` (enabled), `list`, `busy`, `wrong`, `address` (while watched) | `watch("my name", true)` reads the address and the shared network, and `false` stops: only while they can be seen. `setWifi(on)`, `join(name, password)`, `leave(name)`, `forget(name)`, set `scan = true` only while the list is visible |
| `airplane` | `present`, `on` | `set(on)` |
| `hotspot` (this computer giving its connection to others) | `present`, `on`, `name`, `password`, `clients`, `busy`, `wrong`. Only while `network.watch` | `set(on)`, `rename(name, password)` |
| `bluetooth` | `present`, `on`, `list` (`id`, `name`, `kind`, `connected`, `paired`, `trusted`, `battery`), `connected` (connected devices) | `set(on)`, `toggle(id)`, `trust(id, on)` (it may connect by itself), `forget(id)`, set `scan = true` just like network |
| `media` | `present`, `playing`, `title`, `artist`, `album`, `cover`, `app`, `length`, `canSeek`, `canToggle`, `canNext`, `canPrevious`, `canShuffle`, `shuffle`, `canRepeat`, `repeat` (`all`, `one` or empty), `canRaise`, `position()` | `toggle()`, `next()`, `previous()`, `seek(s)`, `raise()`, `toggleShuffle()`, `nextRepeat()` |
| `night` (night light) | `present`, `on`, `temperature`, `from` and `to` (its hours; empty if it is on all the time) | `toggle()`, `set(temperature)` |
| `awake` (keep awake) | `present`, `on` | `toggle()` |
| `clipboard` | `present`, `entries` (`id`, `kind`, `preview`, `thumb`, `starred`, `ts`, `size`) | `copy(id)`, `star(id, on)`, `remove(id)`, `clear()` |
| `load` (how busy it is) | `present`, `cpu`, `memory`, `temperature` (of the processor, in degrees; 0 if unknown) | `watch("my name", true)` starts measuring every two seconds, and `false` stops: only while it can be seen |
| `locks` (of the keyboard) | `present`, `caps`, `num` | `watch("my name", true)`, and `false` stops |
| `warnings` | `hot` (degrees; 0, it is not), `disks` running out of space (`path`, `free`, `size`, `level`: 10 or 5). Only while the theme draws `"alerts"` | |
| `about` | `user`, `host` (the name of the computer), `kernel` | |
| `session` | `can` (`suspend`, `hibernate`, `lock`) | `go("lock")`, `suspend`, `hibernate`, `logout`, `reboot`, `shutdown` |
| `tray` | A list of icons for background apps | |

### Components and icons

Views can use `import Nakar.Parts` and, for rounded designs, `import Nakar.Nacre`—the same components used by apps.
`VIcon { name: "wifi"; size: 18; color: … }` renders system icons; `nakar theme icons` lists all valid names. An unknown name does not throw an error: it renders a fallback or nothing.
Any view that needs text input declares `readonly property bool keys` and receives keyboard focus whenever it is `true`. The base closes what a bar opens (`nakar.panel`) with a click anywhere on the screen. A view of the dock
with something of its own open, such as a menu, gets the same: `keys: true` meanwhile, and a `function dismiss()` that closes it.

`base/neutral/Dock.qml` is the best starting point for a dock or bar; `base/neutral/Bar.qml` is just an empty rectangle.

A bar or dock spans its entire edge with thickness `size`; windows do not overlap that reserved space. Setting `"reach": 420` in `layout` extends the view to
`size` + 420, with the extra area floating above windows. Declaring `property Region hit` defines which regions accept pointer input while the rest passes clicks through:
this is always required with `reach`, and also for a floating dock that does not span edge to edge.

Auto-hide is handled by the base. A view that is in the middle of something the pointer may leave (an open menu, an icon being dragged) declares
`readonly property bool busy` and stays on screen while it is `true`.

The base launcher opens next to the neutral dock's launcher button. If a theme provides its own dock, it opens centered at the bottom; to place it elsewhere, provide `views.launcher`.

The complete reference implementation is `themes/tide`, the built-in theme.

Never call KWin, `hyprctl`, or shell commands from a theme. Never run processes on a repeating timer.

## Checks before shipping

1. `nakar theme review ID`: validates metadata, files, and text contrast against backgrounds. Runs instantly.
2. `nakar theme test ID [OUTPUT]`: runs the same checks and launches the theme on a virtual desktop in light and dark modes with mock hardware. Never touches
   anyone's live session. Every check must pass with ✔.
3. **Inspect the screenshots** in the output folder printed at the end. A ✔ does not tell you if the layout looks good. See [the design rules](design-rules.md).
4. Verify that only files inside your theme were touched.

If something fails while a theme is active, the base falls back to the neutral look and `nakar theme state` reports which piece failed.
Themes execute code: installing a third-party theme requires trusting its author.
Artwork from a game, movie, or brand belongs to its owners: a theme using it is for personal use only and must not be published or committed to this repository.

## Themes from before NakarOS

`scripts/adapt-legacy-theme.sh SOURCE DESTINATION` bridges an existing Quickshell + Hyprland desktop to KWin via
`compat/`. It is only for migrating existing desktops. New themes never use `compat/`.
