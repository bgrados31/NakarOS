# Nako, the mascot

`base/Mascot.qml` decides what Nako does and says, and `Phrases.qml` holds its lines. Nako lives in the bar, resting and speaking from there
(`components/Nakar/Nako/Scene.qml`). When it goes for a walk, or when the bar cannot expand, its body is `MascotSlot.qml` and its speech bubble is `MascotBubble.qml`.
A theme can change its look, its color, and its lines ([create-a-theme.md](create-a-theme.md)), never its permissions.

Nako is drawn entirely by `components/Nakar/Nako/shaders/crab.frag`, with no bitmaps—so it stays sharp at any size and adapts to the theme's
color. `Nako.qml` animates it with springs and defines its gestures. After editing the shader, run `components/Nakar/Nako/shaders/compile.sh`. It only redraws while something is moving. In the bar, left alone, its idle gestures become rarer (up to a minute and a half apart), and with the power saver, a low battery, nobody at the computer, or a full-screen window there are none (`nakar.effort.resting`).

## How Nako expresses itself

- **Symbols** (`Symbol.qml` and `shaders/symbol.frag`): comic-style icons next to its head. One at a time, and always for a reason:

  | Symbol | When |
  |---|---|
  | `exclaim` · `question` · `idea` | Warns or gets startled · doubts or asks · gets an idea or offers a tip |
  | `heart` · `sparks` · `note` · `laughter` | Affection · celebrates · music is playing · laughs |
  | `drop` · `cloud` · `anger` · `no` | Trouble (low battery) · sadness (offline) · poked too many times · refuses |
  | `dots` · `stars` · `zzz` · `done` | Thinking · dizzy · sleeping · finished a request |
  | `bubbles` · `pearl` | Passing time blowing bubbles · found something under the sand |

  Each gesture and mood has its own default (`meaning` and `feeling` in `Nako.qml`), and each moment can override it (`signs` in `Mascot.qml`), which takes precedence.
  Any new symbol must express something no existing symbol already covers.
- **Accents**: while typing, an "!" makes it hop, a "?" tilts its head, and an ellipsis makes it look up (`stress`).
- **Emphasis in bold** (`Emphasis.js`): text wrapped in `*asterisks*` is highlighted in the theme color; numbers with units and text in quotes are emphasized automatically.
- **Sound**: two or three soft notes at the start of each line, then silence ([voice.md](voice.md)). Spoken voice is off by default. Nako sounds like water droplets, while
  notifications sound like glass. Designed to be pleasant all day: a single voice, no layering or long reverb, between 220 and 1800 Hz, and well below peak volume.
  At night (9 PM to 7 AM), `Sound.level` lowers it to less than half; alarms and timers stay at full volume.

## The sand

`Sand.qml` and `shaders/sand.frag` draw the sand mound in two layers, one behind Nako and one in front—so you see it sitting inside the hole.

- **Coming and going**: when leaving or returning to the bar, Nako usually burrows into one spot (`sink`) and pops out of the other (`emerge`); occasionally it jumps or walks in.
- **Traveling** (`burrow` and `surface` in `MascotSlot.qml`): tunnels underneath the desktop so only the moving sand mound is visible.
- **Idle antics**: builds a sandcastle that eventually collapses (`castle`), digs up an item (`treasure`), sneezes sand, and sleeps tucked into the sand.

- **At the beach**: lounges under its umbrella, and naps beneath it during the day.

Its props (surfboard, umbrella, fishing rod, and whatever it fishes up or buries) live in `Prop.qml` and `shaders/prop.frag`.

## The sea and windows

- **The wave** (`wave` in `Mascot.qml`; "make a wave", "surf"): sweeps across the entire screen above the dock while Nako surfs it. Drawn by `Wave.qml` in its own
  click-through window, `base/SeaSlot.qml`, which only exists while the wave is passing. `level` (in `Wave.qml`) and `level` (in `shaders/wave.frag`) share the same calculation: if you change one, update the other.
  On its own, Nako only does this on a clear desktop and at most once every forty minutes.
- **Peeking** (`lookOver`): pokes its head out from behind the active window if there is room above it. If the window moves or closes, it ducks back down.
- **Fishing** ("fish something"): whatever it catches goes into its collection. If Nako is out on the desktop when a notification arrives, it reels it in with the sender's icon.
- **Burying** (`bury`): when something is moved to the trash, Nako digs a hole and buries it. Pure theater—it only watches the trash folder and never touches the file.

In light quality mode, or with animations disabled, none of these run. With "Mischief" turned off, they only happen when asked.

The sand sound effects share exact timings with the gestures (`brand/sounds/make.py`): if you change one, update the other.

## The tour

The first time a user logs in, Nako introduces the real desktop: it dims the screen, spotlights each area, explains it, and invites the user
to try it. If the next area is far away, Nako burrows into the sand and pops up there. It can be skipped with "Skip" or Escape, and replayed from the launcher or with
`nakar desktop tour`. The steps live in `base/Tour.qml` and are rendered by `base/TourSlot.qml`. A theme tells Nako where each element sits via
`places` ([create-a-theme.md](create-a-theme.md)); anything omitted is explained without a spotlight.

## What Nako can do

- **No accounts or internet required**: typed or spoken commands ([voice.md](voice.md)), alarms, reminders, computer notifications, and games.
- **With the user's AI agent** (`base/Agent.qml`, `nakar agent`): anything Nako does not understand can be forwarded to Claude, Codex, or any
  configured command. It uses the user's existing CLI session—NakarOS never sees API keys. Only that single prompt reaches the agent, with no
  tools or file access, and by default Nako asks for permission every time.
- **With GitHub** (`gh`): checks every five minutes and reports each update once—review requests, failing checks, requested changes,
  merge conflicts, and approvals. Read-only.
- **Reviewing a PR**: only when asked. Sends the PR text to the agent and saves the review in `Documentos/Nako`. Everything inside
  the PR is treated as untrusted data; because the agent has no tools, it cannot execute instructions from the PR either.

Nako never deletes, moves, or closes anything on its own, and stays hidden in fullscreen mode and Do Not Disturb.

## What Nako does for the user

File operations live in `rust/helpers/` and return JSON (`nakar errand | downloads | memories | bottle`); the desktop calls them via `base/Tool.qml`,
one at a time. Nothing leaves the computer.

- **Errands** (`base/Errands.qml`): drop a file onto Nako—in the bar or on the desktop—and it offers what it can do: shrink, convert, merge into a PDF, extract
  audio, compress. The result is written next to the original under a new name; **the original is never modified**, and cancelling mid-way leaves no leftover files.
- **Downloads** ("organize my downloads"): previews the proposed layout and waits for confirmation. It never touches folders, in-progress downloads, or recent files, and can be
  undone with one click. Once a week it checks if too many loose files have piled up and asks if you want them sorted.
- **Focus** (`base/Focus.qml`; "let's study for 25 minutes"): silences notifications, reads quietly beside you, and when time is up summarizes what arrived and suggests a break.
  The timer survives logging out. Notification settings are restored to their previous state afterward.
- **Memory** ("remember the key is in the blue drawer", "where is the key?", "forget about the key"): stored in an unencrypted file in the user's home folder,
  which is why it refuses passwords. View and delete entries in Settings › Mascot.
- **While you were away**: when you return, Nako reports how many notifications and downloads arrived while you were gone, without reading their contents. Disabled while the screen is locked.

## Its collection, beach, and bottles

- **Display case and beach** (`base/Treasures.qml`, `nook` panel): everything Nako fishes up, digs up, or catches from a wave is saved. Every few unique finds unlock a new
  decoration for its beach. The beach is also available as a widget (`nakar:Beach`), sharing the exact same state. Adding a treasure takes one line in `kinds` and its shader in `shaders/treasure.frag`.
- **Messages in a bottle** (`base/Bottles.qml`, `letter` panel): send a note to another user on the same computer, to your future self, or as a `.bottle` file for another NakarOS machine.
  No server is involved. Between local users, bottles pass through `/var/lib/nakar/bottles/PERSON`, where anyone can drop one off and only the recipient
  can read it; the sender is verified by the filesystem, not the bottle itself. Incoming files are treated strictly as data: plain text and one photo, nothing else.

## Drawing new items

Accessories, treasures, and props share the same approach (`piece` in the `.frag` shaders): every part has **height**, from which lighting, shadow, and
highlights are derived. A flat single-color shape immediately looks like a paper cutout. Each piece has at least volume and a material (knit, leather, glass, wood…).
Hats are centered, resting on the forehead behind the eyes (`hat`). In pixel mode (`grid > 0.0`), heights are omitted in favor of flat colors.

## Weather

Tell Nako "I live in Valencia", or pick a city in the "Weather" widget, and Nako knows the forecast: it answers "what's the weather?",
"is it going to rain?", or "what's the weather tomorrow?", warns you if rain is coming soon, and puts on a scarf, sunglasses, or umbrella. Without a city, no network requests
are made. With one set, `nakar sky` sends only that city's coordinates to [Open-Meteo](https://open-meteo.com) (free, no account, CC BY 4.0)
every thirty minutes. Run `nakar sky remove` to clear it.
