# Changelog

## 0.1.0 — 2026-12-28

The first release, for iced 0.14 and `lumora-fx` 0.3.

- **Parts**: buttons with a word or an icon, checkboxes, switches, segments, chips, tabs, selects, fields, a
  command palette, sliders, knobs, faders, a curve with points to drag, meters, readouts, badges, spinners,
  menus, dialogs, floating windows, lists, tables, forms, folds, cards and panels. Every one that takes the mouse
  has its states: hover, pressed, focus, disabled and, where it can be on, checked.
- **The look as data**: `scheme::Palette` and `scheme::Options` build a `Look`, set for the window or for a part
  of it (`scheme::scope`). A dark and a light sample.
- **One table of sizes** with the names of Tailwind, `standard::scale`.
- **States in OKLCH**: hover and press step the lightness of a colour and keep its hue.
- **Light and motion**: shadows, glow and lamps from `lumora-fx`, one clock for a window, smooth changes of
  colour, reduced motion.
- **A scene behind the window**, `light::world`: a picture of the application's own (`Scene`) in the gaps between the
  panels, or the ground the whole window lies on, with panels of glass.
- **For lists and layouts**: `lazy_list`, `reorder`, `query`, `slide`.
- **`testing`** (a feature): a window without a window, parts found by role and name, frozen clocks, frames
  against reference pictures.
- **`inspect`** (a feature): a plate over the window with the box, the role and the tokens of the part under the
  mouse.
- **Room to grow**: types with public fields and enums are `#[non_exhaustive]`, so a field or a variant added
  later breaks no application.
