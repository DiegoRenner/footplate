# gpui-kit spike: how to run it

A throwaway program for bead footplate-pcn8: one window drawn with gpui-kit
0.12.0's own components, an agent group's Edit… panel as footplate has it, a
virtual list of 2,000 rows of mixed height, and one each of a text input, a
switch, a menu, a primary and a plain button, in a theme carrying footplate's
palette. What it showed is written up in
`docs/design/2026-12-03-gpui-kit-spike.md`. It is not footplate's product code,
and it is deleted once the decision it was made for is taken.

## The command

On the Mac, from a footplate checkout:

    cd spikes/gpui-kit
    cargo run --locked

`rust-toolchain.toml` has rustup build it with Rust 1.100.1, which rustup
fetches on the first run: gpui-pre 0.3.15, which the kit brings, does not
build on 1.99. footplate itself stays on the default toolchain. The first
build compiles the kit and Zed's gpui snapshot from nothing, a few minutes.

## Trying it

- Scroll the list on the right; it holds 2,000 rows of one to four lines.
- Press the Model field near the window's foot: its list opens upward,
  over the panel, since there is no room under it.
- `Light` and `Dark` at the top switch the look (or the keys `l` and `d`
  while nothing has focus).
- The `⋯` button opens the menu; the switch turns.

The shots were taken by `./shot.sh <light|dark> <model|middle> <out.png>`,
which opens the window with `SPIKE_LOOK` (`dark`), `SPIKE_OPEN` (`model`,
which presses the Model field once the window has drawn) or `SPIKE_SCROLL`
(`middle`, the list at row 1,000) and captures it with `screencapture`.
