---
name: footplate-screen
description: Use before changing what the footplate window shows, and when reviewing such a change.
---

The screen rules are docs/look.md `What every screen shares`: read it first; this list is how to build and check them.

- **Leave help in tooltips or docs.** Use titles, labels and states instead of explaining paragraphs or large headings, because prose costs every visit. e.g. the Agents head holds its entry name and count pills (`src/window/agents.rs:1334`).
- **Act at once.** Apply the person's reversible act as they make it: a switch for two states, pulled back to undo; one step of undo by key for an edit. Confirm only what cannot be undone, as a popover; use a card only for what crew proposes. A question before an undoable act is a toll. e.g. settings changes draw and persist immediately (`docs/window.md:1543`).
- **Float what opens.** Menus, popovers and panels float over the page (`deferred(anchored()…)`) so that opening one moves nothing and a window test holds the bounds below it. A page that jumps on open loses the person's place. e.g. `menu_control` (`src/window/providers.rs:1397`) and its bounds test (`src/window.rs:23766`).
- **Fail at the row.** Show a failure at its row, in the yard's words, with the fix as a button, so the person never hunts for what broke. e.g. the step button and refused line (`src/window/providers.rs:1608`, `src/window/providers.rs:1613`).
- **Give every act a key.** Show it in the act's menu and the page's key hint bar; ⌘ on macOS is Ctrl on Linux and Windows, in both. The keyboard then reaches everything, and a shown key teaches itself. e.g. the key bar's contract (`docs/look.md:168`) and platform spelling (`src/window.rs:134`).
- **Group by nearness** before adding boxes or lines. Space already says what belongs together, and each box is one more thing to see. e.g. a band's caption over its value, in the shared column (`src/window/agents.rs:735`).
- **Take spacing, sizes and colours from docs/look.md only.** One-off values make a screen disagree with its neighbours. e.g. the palette and measure sources (`docs/look.md:10`, `docs/look.md:73`).
- **Give column widths as min, ideal and max,** so one layout holds at the window's floor and in a wide window. e.g. the list's ideal width and available-width cap (`src/window/metrics.rs:113`, `src/window/metrics.rs:117`).
- **Give a small mark a full hit area,** and let focus order follow what the eye reads. Tiny marks are hard to hit, and a Tab that jumps loses the place. e.g. the menu target and its height check (`src/window/providers.rs:1418`, `src/window.rs:23829`), and Agents focus order (`src/window/chrome.rs:4366`).
- **Sink a pressed control slightly,** so a press is felt. Use gpui's active state for the offset; e.g. the filled button's pressed treatment (`src/window/ask.rs:1118`).
- **Ease motion,** where a bead asks for any. Use easing and animate position and opacity only; linear timing feels mechanical, and animating layout size moves the page. e.g. `--ease-out` (`yardr-design/tokens/motion.css:4`).
- **Make a window that is not in front look it,** so the person sees which window takes their keys. e.g. `Footplate::front` tracks activation (`src/window.rs:1002`); draw its inactive state.
- **Pass the squint test.** With detail blurred, keep the first thing, the second thing and the groups clear, because hierarchy lives in mass and tone. e.g. the card's single filled control (`docs/look.md:249`).
- **Judge the rendered shot, not the source.** Where the bead names a drawing, attach one image per state with the build and drawing side by side at equal size in dark and light, and name each difference left, because code that reads right can draw wrong. e.g. shot size and look controls (`docs/building.md:310`, `docs/building.md:313`).
- **Look at Zed first.** For a floating menu, hover and press, a focus ring or list density, study the gpui app before drawing your own. e.g. its context menu (`zed-industries/zed/crates/ui/src/components/context_menu.rs:53`), popover (`zed-industries/zed/crates/ui/src/components/popover_menu.rs:128`) and button traits (`zed-industries/zed/crates/ui/src/components/button/button_like.rs:16`).
