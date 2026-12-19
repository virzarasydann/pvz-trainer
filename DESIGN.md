# DESIGN.md — PvZ Trainer window

Design the trainer's floating window (300x420, always-on-top, undecorated)
in Linear's post-2024 dark minimal style. This file is the visual spec for
the egui UI in Task 7 polish; functional behaviour stays as defined in
PLAN.md.

## Layout

- One compact column, no tabs, no sidebar. Header row, status line,
  five checklist rows, plant slider row, footer row.
- Header: monochrome workspace mark (simple leaf glyph or "PvZ" wordmark
  in Inter Display, no gradient), title "PvZ Trainer" 13px medium, and
  Minimize / Close icon buttons at the right. The header is the drag
  handle for the undecorated window.
- Status line: process name and build hash prefix in 12px muted text,
  tabular-nums for the hash. A small status dot: muted indigo when
  attached, neutral grey when waiting for the game, amber only for a
  real warning (profile mismatch, elevation needed).
- Checklist: five selectable rows, 32 to 36px tall each. Each row has a
  checkbox, label in Inter 13px, and a right-aligned hairline pill tag
  with a colored dot showing state (off = grey dot, on = indigo dot,
  unavailable = hollow dot). Unavailable rows are dimmed and carry the
  reason as a tooltip, never as inline clutter.
- Plant slider: left/right chevron buttons, centered label
  `ID: Name` in tabular-nums (for example `43: Cattail`), and kbd chips
  `PgUp` / `PgDn` showing the hotkeys. Imitater shows an "experimental"
  pill tag until its runtime test passes.
- Footer: one quiet line, 12px muted, for the last action or error.
  No buttons competing with the checklist.

## Color system

LCH-derived calm near-black surface ladder:

- Outer chrome (window frame, header): `#0B0C0E`, dimmer.
- Primary content pane: `#121316`, subtly elevated.
- Row hover / selected row: one step above the pane, still near-black,
  never a saturated fill.
- Borders: 1px hairlines, `rgba(255,255,255,.07)`, between header,
  status, checklist, slider, and footer. No heavy shadows; at most a
  soft, short drop shadow under the whole window.
- Accent: muted indigo `#5E6AD2`, reserved for active selections and
  primary actions only — checked checkbox, active pill dot, slider
  focus ring, attached status dot. Nothing else is indigo.
- Text: primary near-white on the pane, secondary muted grey for
  status, footer, and disabled rows. Both meet WCAG AA contrast
  against `#121316` and `#0B0C0E`.

## Type

- Inter 13px for UI copy; Inter Display for the title and any larger
  heading. Medium weights for labels, regular for status and footer.
- Tabular-nums for plant IDs, counters, and the build hash prefix so
  values do not jitter when they change.
- No decorative fonts, no all-caps shouting; sentence case labels.

## Density and details

- Compact 32 to 36px selectable rows, 8px horizontal padding inside
  rows, 12px window padding. No large padding anywhere.
- Subtle status icons only: dot, check, chevron, minus, x. Monochrome
  line icons, same stroke weight, no colored icon clutter.
- Hairline pill tags with colored dots for state; kbd shortcut chips
  with hairline border and slightly elevated surface.
- Checkbox: hairline border square, indigo fill with white check when
  on, dimmed when unavailable.

## Motion

- Crisp 120ms transitions on hover and selection (row background,
  pill dot, checkbox fill). Nothing bounces, nothing glows.
- Respect prefers-reduced-motion: disable transitions entirely and
  apply state changes instantly.

## Avoid

- Glowing top spotlights, purple gradient logos, noisy colored icon
  clutter, heavy shadows, large padding, saturated backgrounds,
  emoji as UI icons, and any decoration that competes with the
  checklist.

## Responsive behaviour

- Fixed logical size 300x420 at 100% scale; the layout scales cleanly
  with OS DPI (125%, 150%) without clipping: rows keep their height
  ratio, text truncates with ellipsis before it wraps, the slider
  label shrinks before the chevrons move.
- Window stays usable at the smallest size: all five rows, slider,
  and footer remain visible without scrolling.

## Accessibility

- WCAG AA contrast for all text and state indicators; state is never
  conveyed by color alone (dot plus pill text, check plus label).
- Full keyboard path: Tab through rows and slider, Space toggles,
  PgUp/PgDn change plant, visible indigo focus ring.
- Reduced-motion respected as above.
