# Languages

The texts are written **in English in the code**. Every other language is one file, such as `languages/es.json`, with all the texts and their translation.
The screens (QML) and the engine (Rust) read the same file. The language is the system's (`LANGUAGE`, `LANG`): it is chosen in Settings and applies from the
next session. Whatever has no translation shows in English: nothing breaks.

## Writing a text

| Where | How |
|---|---|
| QML and JS | `qsTr("Save a copy")` |
| With data | `qsTr("%1 of %2 left").arg(a).arg(b)`, never `a + " of " + b + " left"`: the order changes from one language to another |
| One word with two meanings | `qsTr("Open", "schedule")`; in the file, `"Open": {"": "Abrir", "schedule": "Abierto"}` |
| Singular and plural | `Format.plural(n, qsTr("photo"), qsTr("photos"))`. Inside a sentence, the whole sentence in both forms |
| Rust | `t("Couldn't save")`; with data, `tr!("{n} files left", n = left)`. Crate `nakar-language` |
| Name, description and keywords in the launcher | In the `.desktop` file, in English only: `scripts/desktop-texts.py` adds the other languages when the package is built |
| Widgets, themes and wallpapers that come with NakarOS | The name in `widget.json` or `theme.json`, in English. What a person makes keeps the name they gave it |
| Fixed lists in JS | Inside a function, not in a constant of a `.js` file. Identifiers (`id`, `act`) are never translated |
| Not to be translated | `// untranslated` at the end of the line (or alone, on the line before), or everything between `// untranslated: from here` and `// untranslated: to here` |

- Whole sentences. Never in pieces, nor with plurals or capitals added on (`"photo" + (n > 1 ? "s" : "")`).
- Capitals in the angular design: `qsTr("Save").toUpperCase()`, so the text isn't there twice.
- The program **decides by `code`**, `id` or `act`, never by comparing the text on screen.
- Dates, numbers, currencies and sizes come from `Qt.locale()` or `Format`; a percentage is `qsTr("%1%")`. Never `"1,234.5"` or `"mm/dd"` by hand.
- Leave room: Spanish is a quarter longer than English and German a third. Buttons are as wide as their text.
- Plain words, as a person would say them. A translation says the same thing, not the same words.

## Adding a language

Copy `languages/es.json` to `languages/fr.json` (or `pt-BR.json`) and translate the right-hand side. Nothing else has to be touched.
What Nako and the launcher understand when typed or spoken is apart, in `rust/orders` and `rust/finder`: today, Spanish and English.

## Checking

`tests/languages/run.sh` fails if a text doesn't go through the translation, if a language lacks texts or has too many, or if a translation doesn't keep
its data (`%1`, `{n}`). `… loose FOLDER` lists the texts of a folder that don't go through it; `… lacking es`, the ones a language still needs, ready to fill in.
`tests/languages/pending.txt` says what hasn't been converted yet.

The tests of the desktop and the apps run in Spanish, so they also prove that the translation reaches the screen. In another language:
`NAKAR_LANGUAGE=en_US.UTF-8 tests/apps/run.sh …`.

If two branches changed the same file, `scripts/join-languages.py` merges it.

## How it works

Quickshell loads no translations. When `nakar` opens an app or the desktop it also loads a small Qt plug-in (`language/language.cpp`) that
sets them before any QML file is read. It is built with the package (`nix/language.nix`); without it, everything shows in English.
KDE opens the lock screen, which loads the same texts as a QML module (`language/lock.cpp`). The boot menu takes its own when it is built, and the installer changes language on the spot with the `speak` of that same module.
