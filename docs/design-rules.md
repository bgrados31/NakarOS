# Design rules

Mandatory for anyone designing or building a NakarOS screen, human or agent. There is one test: **place a vertical or horizontal straightedge on the screenshot, and everything that should line up aligns to the pixel.**

Themes follow Alignment and Order for their bar, dock, and panels. Rules that name components (`Slab`, `Columns`, `rule`…) apply to apps.

## Alignment

1. **One margin per window.** Bars, panels, titles, cards, lists, and bottom bars all start on the same left line and
   end on the same right line. With a sidebar, the content area has its own single pair of lines.
2. **One value for that margin**: 16 px, or 10 px when the window is narrower than 620 px. The same spacing separates islands from one another.
   Read it from `Theme`, never hardcode numbers per app.
3. **Section headings start where their content starts.** No 8 or 10 px indents "to let it breathe".
4. **Align what is visible, not the bounding box.** An icon centered inside an invisible box looks misaligned against a heading: either give the box
   a visible card or start the graphic flush with the edge.
5. **Grids fill the full width**: the last column ends on the right line. Horizontal and vertical gaps are identical (12 px).
6. **Consecutive grids share columns.** If a section uses double-wide cards, they span exactly two columns of the neighboring grid.
7. **Lists live inside a panel** that runs from edge to edge of its column. Every column and its header start at the same x-position.
8. **Side-by-side panels start and end at the same height.** Content starts at the same distance below the top bar in every app.
9. **Within a row, everything is vertically centered on the same line**, with buttons and inputs sharing the same height.

## Order

10. Use a tight spacing scale: 4, 8, 12, 16, 24, and 32. No stray 7, 10, 14, or 18 values. The only exception is the narrow-window margin.
11. Equal elements share equal metrics: size, corner radius, typography, and spacing. Anything repeated belongs in `components/`, not copy-pasted.
12. One primary action per screen and no duplicate buttons.
13. Long text elides with an ellipsis. It never pushes siblings, overlaps, or resizes its card.
14. Nothing shifts position on hover, selection, or load: reserve its space up front.
15. Narrow and short windows follow the exact same rules.

## Proportion: nothing stretches without a reason

The flaw to avoid: full-width cards with a label on the left, a button on the right, and empty space in between.

16. **A card is only as wide as its content needs.** If the gap between the text and its button is wider than the text itself, the layout is unbalanced.
17. **Wider windows fit more items, not the same items stretched farther apart**: more columns, a side panel, or richer details.
    - Standalone items (apps, documents, notifications): cards in a grid, around 330 px wide.
    - Label-and-control settings and short lists: panels 380 to 620 px wide, in two columns (`Pairs`).
    - A wide header either puts something useful on its right side (up next, metadata, details) or drops the card background.
    - Full-width layouts are reserved for multi-column data tables, long-form text, images, and timelines.
18. **A small fixed group never leaves a lone orphan card on the last row** (`Columns` with `count`).
19. **Sections are arranged in rows, not two independent columns.** Neighboring sections share the same title baseline and their panels end at the
    same height; rows inside them all share the same height (48 px). `Pairs` handles this. Pair sections that belong together and have similar lengths;
    a much longer section spans the full row (`whole`). An embedded graphic is 48 px per row minus 16 px. Example: `tests/apps/sample`. `Duo` is reserved for a primary view paired with a different kind of side panel.
    The flaw to avoid: a section on the left starting halfway down the section on the right.
20. **Options in the same group have the same width**, and nothing rests on top of another element's border.
21. Empty background below content is fine: never pad it with filler or stretch elements to cover it.

## Life: neither a template nor a show

22. **No colored stripe on the left edge** of a card or a row. What is chosen says so with its background.
23. **Delete text that repeats what is already seen.** A title does not need a sentence below it explaining it; a hint stays only if it changes what the person would choose.
24. **Plain words.** "Disk", not "Where your new life begins". The button says what it does.
25. **Never a window on top of another window.** What is asked halfway opens in place, inside its row. One dialog at most, to confirm what cannot be undone.
26. **Labels are for exceptions.** If every row has one, none says anything. What we recommend goes first and already chosen, without a "Recommended".
27. **The whole row can be pressed**, not only its button or its circle.
28. **One skeleton while loading**, with the shape of what is about to arrive, and in its place (rule 14).
29. **When it looks finished, look again and delete something.** And before inventing a screen, see how good programs solve it.
30. **Movement has a reason**: where something comes from, what changed, what answers to the finger. Going forward and going back enter from opposite sides; a key that is pressed sinks. Between 100 and 600 ms, and
    nothing to wait for. With `Theme.plain`, none. A correct but lifeless screen is not finished either: each one deserves one detail that belongs only to it.

## The two designs

These rules apply to both. The native design (`nacre/`) and the angular design (`tactical/`) differ in everything else. In the angular design, preserve its
existing layout: fix misalignment, do not redesign it.

## Before signing off on a screen

- Inspect screenshots at wide, narrow, and short sizes, in both light and dark modes, checking left, right, and top edges with a straightedge.
- State in your report which screens were measured. Reviewers measure again and reject any screen that fails.

## Components that already enforce this

In the NakarOS design, you do not need to write these measurements by hand:

| Component | Purpose |
|---|---|
| `Theme.rim` | Window margin and spacing between islands and panels: 16 px, or 10 px on narrow windows. |
| `Theme.under` | Where content starts below the top bar. |
| `Theme.gutter` | Gap between cards in both directions: 12 px. |
| `TopBar`, `ActionBar`, `TabStrip` | Already aligned to the grid lines. |
| `Slab` | Background for any card (radius 20) or panel (radius 26): hover, selection, keyboard focus, or drag target states included. |
| `SectionHead` | Section title with its count and right-aligned action buttons. 24 px spacing between sections. |
| `Columns` | Edge-to-edge grid layout. Sections sharing one share column tracks, and a large card uses `span`. With `count`, the last row never looks lopsided. |
| `Duo` | Two panel columns when space allows, stacking vertically otherwise. Primary content inside, secondary in `side`; `aside` sets its width. |
| `Pairs` with `Section` | Row-aligned sections: matching title baselines and equal panel heights. Stacks vertically when narrow. |
| `Switch` | Standalone toggle switch when the label is already beside it (e.g. a row with an image). With a label, use `Toggle`. |
| `Toggle`, `PickRow`, `FieldRow` | Standard 48 px rows inside a `Section`: a toggle, a multi-choice picker, or any other control. No manual margins. |

## The automatic ruler

In tests, `rule NAME` measures the window and fails if anything starts or ends off its alignment line, reporting which item failed and by how many pixels. Add one for
each screen and each size in the `sizes*.steps`. It inspects items carrying one of these `objectName` values (`Slab` and `SectionHead` set theirs automatically):

- `edge`: the first item in a row starts on the left line, none exceeds the right line, and gaps within a row are uniform.
- `row`: same as above without checking gap uniformity, for rows of miscellaneous controls.
- `width`: spans from left line to right line.
- `panel`: a sidebar; content ends one margin before it.
- `column`: each side of a `Duo`; its children are measured against that column's lines. If both sides have equal width and their titles do not
  align, it fails—those should be `Pairs` sections instead.
- `pair`: each `Section` inside `Pairs`; sections in the same row start and end on the same lines. If a section is empty, set `stretch: false` so it stays sized to its content, top-aligned with its neighbor, without stretching empty space.

It cannot inspect inside a panel or judge aesthetics: always look at the screenshots too.

## Windows

Windows are styled by `windows/` (two KWin modules), not by individual apps:

- **Every window** shares the same corner curve (20, `[Nakar] Radius` in `kwinrc`, set by the theme), a 1 px border, and the same shadow—our apps, KDE apps, and client-side-decorated apps (Firefox, GNOME). Maximized or fullscreen windows are square with no shadow.
- **One title bar only.** NakarOS apps draw their own; all other apps get the system title bar (42 px tall, with classic − ▢ × glyphs and a red × on hover). Colors come from `themes/*/schemes`.
- **Maximized, a single strip**: the bar of the desktop carries the title and the buttons, in the color of the window (`carried` in `AppWindow`; `TopBar` and `WindowButtons` already hide theirs).
- **Breathing room**: 8 px gap from the bar, dock, screen edges, and between half-tiled windows. No window opens behind the dock; if it doesn't fit, it shrinks.
- A new app never draws its own window shadow or rounded outer corners. Anything placed near the edge keeps at least `Theme.rim` of inset so the corner curve never clips it.

## Power consumption

An idle window never redraws: every frame costs battery. Measure with `tests/apps/rest.sh THEME OUTPUT APP` and, for a specific
interaction, with `measure_frames` and `frames "what" LIMIT` (see `music/consumption.steps`).

- A `Behavior` on a value that changes several times per second (a progress bar, a level meter) never settles: animate only large jumps, as `Fill` and `Tide` do.
- Anything that moves on its own uses a slow `Timer` and stops whenever the window is not active (`Window.active`) or when `Theme.plain` is true. Every tick costs two frames.
- Never use `loops: Animation.Infinite`.
