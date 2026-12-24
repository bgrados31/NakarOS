# The NakarOS brand

**Name.** NakarOS, from *nácar*, Spanish for mother-of-pearl. The factory theme is called Tide.
**Motto.** Change the light. Everything else stays in place.
**Idea.** Mother-of-pearl has no color of its own: light gives it one. The system is the shell; each theme is a different light.

## Symbol
An N made of two drops of empty space in a sheet of mother-of-pearl.
- `symbol-nacre.svg` at 32 px or larger. `symbol.svg`, in a single ink, for smaller sizes and stamps.
- Clear space around it: a quarter of its side. Do not rotate it, add a shadow, or reorder its colors.

## Color
| Name | Value | Use |
|---|---|---|
| Foam | `#EFF8F5` | Surfaces and glass by day |
| Abyss | `#07262F` | Text by day |
| Black | `#000000` | Background by night; pieces use `#1C1C1F` |
| Coral | `#FF6B4A` | Accent. As text on light: `#B93A1E` |
| Lagoon | `#2FB9B5` | Reflections |
| Peach | `#FFC9A3` | Reflections |
| Lilac | `#C7B5FF` | Reflections, sparingly |

Vivid colors announce something. When nothing is happening, the glass leads.

## Type
- **Nakar** for headlines, the clock, and the brand. It is our own: it starts from the skeleton of Gabarito (OFL), its strokes
  melt together where they touch, like drops, and its N is the one in the symbol. Built with `type/nakar.py`.
- **Figtree** for everything read at length.

## Glass
It refracts the background at the edge, is lit from the top left, and never costs legibility. Nearby pieces join like drops.
Do not imitate macOS: no menu bar, no magnifying dock, no traffic-light buttons.

## Voice
Short, concrete sentences, spoken directly to the reader. Say what is happening and what can be done. Do not promise what has
not been tested. In Spanish, use «tú».

## Files
`wallpapers/` at 3840×2400: `nacre.py` generates `nakaros-*` and `nacre-*`; in `nakaros-seashell-*` the mother-of-pearl image comes
from Gemini (1344×756 originally, enlarged) and `nacre.py --base` adds the name. `boot/` is the startup screen, and `menu/` the boot
menu. The website is in `site/`.
All art is our own. Do not use material from Apple, Microsoft, or Riot.
The wallpapers offered on the desktop are in `themes/tide/wallpapers/`; the mother-of-pearl ones share the same Gemini origin.
