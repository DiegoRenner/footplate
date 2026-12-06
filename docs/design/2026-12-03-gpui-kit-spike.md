# gpui-kit beside footplate: a picture and a count

Spike footplate-pcn8, 3 December 2026. A record of what was tried and measured; nothing under `src/` changed for it. It was asked as the ground for mckean's decision, and mckean decided while it ran (mail 289119, 3 December 2026): footplate moves to gpui-kit. Section 9 is the port plan that decision asks for.

mckean asked for it by mail (289009, 289032 and 289079): footplate looks bad, gpui-kit's components look as they should, and footplate keeps building its own controls wrong. gpui-kit 0.12.0 and gpui-component 0.12.0 (github.com/longbridge/gpui-kit, Apache-2.0) are built on `gpui-pre =0.3.15`, a weekly snapshot of Zed's gpui that the kit's author publishes (this one is of zed@a36d485, as its crates.io description says). footplate is built on `gpui =0.2.2`. The kit cannot be taken on without moving footplate to gpui-pre first, so the spike has two parts: a window drawn with the kit's own components, laid beside footplate's (part 1), and a count of what breaks when footplate is pointed at gpui-pre (part 2).

The spike is `spikes/gpui-kit/`, its own package and workspace; `spikes/gpui-kit/RUN.md` has the command. The shots are on the bead.

## 1. The count, and what a port would take

**The command.** In the worktree only, footplate's two gpui lines in `Cargo.toml` became `gpui = { package = "gpui-pre", version = "=0.3.15" }` (and the dev-dependency the same with `test-support`), and then:

    CARGO_TARGET_DIR=<scratch> cargo +1.100.1 check --message-format=json

with the errors grouped by their code and by the item the compiler names. `Cargo.toml` and `Cargo.lock` were then copied back from the copies taken before, and `git diff main -- src Cargo.toml Cargo.lock` is empty.

Two things had to change before the check could run at all, and neither is an error in footplate's code:

- **The toolchain.** gpui-pre 0.3.15's macros call `str::trim_prefix`, which the yard's stable Rust, 1.99.0, does not have (`error[E0658]: use of unstable library feature trim_prefix_suffix`, from `cargo build` in the spike on 1.99). Rust 1.100.1 (25 November 2026) builds it. A port moves the gate's Mac, the Linux and Windows jobs and every builder's machine to 1.100 or later. The spike pins 1.100.1 in its own `rust-toolchain.toml`; footplate's default toolchain is untouched.
- **The feature.** gpui-pre has no `runtime_shaders` feature, which footplate turns on so that a build needs no Metal toolchain. The check ran without it. Whether gpui-pre's Mac build needs Xcode's Metal toolchain was not tried: the spike built and ran on this Mac, which has it or does not need it.

**The errors.** `cargo check` (the lib and the bin, not the tests) stops at **132 errors** in 21 files (`chrome.rs` 30, `build.rs` 15, `stagefile.rs` 13, `asks.rs` 10, `input.rs` 8, the rest fewer). By kind:

| Kind | Errors | What |
| --- | --- | --- |
| Changed signature | 102 | `Window::focus(&handle)` now takes `cx` as well (**89**); `Element::paint` gained arguments (4); `flex_grow()` and `flex_shrink()` now take the factor (3 and 2); `truncate_line` (1); a closure given one argument more (1); text truncation now hands `(SharedString, Cow<[TextRun]>)` back where it handed a string (2, `input.rs`) |
| Changed type | 19 | `ListState`'s scrollbar offsets (`max_offset_for_scrollbar`) are now a `Point` where footplate reads `.height` of a `Size` (**9**, the chat's place keeping in `chrome.rs`); `BoxShadow` has a new field `inset` (**8**); `gpui::Menu` has a new field `disabled` (1); `ClipboardEntry` has a new variant `ExternalPaths` that a `match` must take (1) |
| Removed or moved | 5 | `gpui::Corner` is no longer at the crate's root (**3**); `Application::new` is gone, since the platform is a crate of its own now (`gpui-pre-platform`, `application()`) (1); `WrappedLine` is no longer `Clone` (1) |
| New in gpui | 2 | `IntoElement` is now implemented for footplate's `select::Text` and `LineElement` by a blanket impl, which conflicts with footplate's own (2) |
| Features footplate leaned on | 4 | `objc2-app-kit` items (`NSVariableStatusItemLength`, `statusItemWithLength`, `NSArray::iter`) and socket2's `TcpKeepalive::with_retries`, which compiled only because gpui 0.2.2 turned on features of those crates that footplate's `Cargo.toml` does not name (`tray.rs`, `main.rs`, `api.rs`) |

The five most frequent: `Window::focus` (89), `.height` on a `Point` (9), `BoxShadow { inset }` (8), `Element::paint` (4), and `gpui::Corner` with `flex_grow` (3 each).

The count is a floor. rustc stops before borrow checking when type checking fails, so errors of that kind would show only once these are fixed.

**The tests.** `cargo +1.100.1 check --all-targets --message-format=short`, in the same swap and put back the same way, stops at 131 errors in the bin (one fewer than above, under the test features) and **218 in the bin's test build**: 87 more, in the test code, of the same kinds (most of them `focus` and the `Point` field). Nothing at the type level says gpui-pre's test harness (`TestAppContext`, `VisualTestContext`, the debug selectors) changed under footplate's tests; how they behave was not run.

**The crates "in gpui's tree already".** Every one still resolves, at the same version as today: the check's `Cargo.lock` held the same base64, rustls, rustls-native-certs, socket2, sha2, flate2, sha1_smol, image, block2, objc2 family, x11rb, zbus, async-io, windows-sys, getrandom 0.4 and rand_core 0.10 as main's (compared package by package; the lock shrank from 792 packages to 575, since footplate's check carries no platform crate). What changes is who shares them. In the kit's tree (`cargo tree -i <crate> --target <triple> -e normal` in `spikes/gpui-kit/`, which brings gpui-pre's platform as a port would), gpui-pre still brings flate2, image and getrandom 0.4 on all three systems, the objc2 family and block2 on the Mac, and x11rb, zbus, async-io, socket2, sha2 and sha1_smol on Linux. It no longer brings base64 0.22 (it uses 0.23), rustls, rustls-native-certs or rand_core 0.10 on any system, nor socket2, sha2 or sha1_smol on the Mac, nor windows-sys 0.61 on Windows. Those stay footplate's, at no cost but their own build: the comments in `Cargo.toml` that call them free would be wrong for them.

**The estimate: three to five beads to stand footplate on gpui-pre, before any kit component is used** (section 9 orders them). It rests on the count above and on what it does not reach:

1. *Compile* (one bead). 114 of the 132 are mechanical: the `focus` argument (89), the `Point` field (9), the `inset` field (8), the flex factors (5), the `Corner` path (3). The other eighteen need reading (the paint and text-shaping signatures, the blanket `IntoElement`, the platform's start in `main.rs`, `WrappedLine`, the clipboard's new variant) and the four feature lines in `Cargo.toml`, with the toolchain moved to 1.100.
2. *Tests* (in the same bead, since the gate runs them: a bead lands only with `cargo test` green). The 87 errors in the test code are of the compile's kinds; what 1,463 tests on gpui-pre's test platform do when run is unknown, and a second session may be needed for it.
3. *What shows* (one or two beads). footplate works around gpui 0.2.2 in places that `AGENTS.md` names: `ui::shorten` because `truncate()` clipped mid-glyph, the debug selectors' buffers that 0.2.2 never clears, the root text size read before the root's element. Each may have changed under it. Every shot state in light and dark would be taken again and compared.
4. *Linux and Windows* (one bead). gpui-pre's Linux and Windows backends are new crates (`gpui-pre-linux`, `gpui-pre-windows`, `gpui-pre-wgpu`), and the `libc` hold in `Cargo.toml` exists for one of 0.2.2's Linux dependencies.
5. *Taking the kit* is then one bead per family of controls (section 3), after one bead for the theme (section 2).

The range is the unknown size of items 2 and 3. A rename would not shrink it: gpui-kit's own `gpui-fast` backend is a third gpui and was not tried.

## 2. What the kit's theme took of look.md

The spike gives the kit one theme file (`FOOTPLATE_THEMES` in `spikes/gpui-kit/src/main.rs`), the kit's own JSON format loaded by `ThemeRegistry::load_themes_from_str`, one theme for light and one for dark, and switches between them with `Theme::change`. Every value in it is a token of `docs/look.md`.

**Taken.** The kit's theme has a slot for each of these, and the shots show them:

| look.md | The kit's key |
| --- | --- |
| ground | `background`, `list.background`, `title_bar.background` |
| side | `muted.background`, `sidebar.background` |
| raised | `popover.background`, `secondary.background` |
| line | `border`, `input.border`, `sidebar.border` |
| strong | `secondary.active.background`, `switch.background` (off), the scrollbar thumb |
| open | `accent.background` (a list's hover and chosen row), `list.active.background` |
| text | `foreground`, `popover.foreground`, `secondary.foreground` |
| faint | `muted.foreground` |
| button, and its hover and pressed | `primary.background`, `primary.hover.background`, `primary.active.background`, white on it |
| accent | `ring` (the focus ring), `list.active.border` |
| link | `link`, `link.hover`, `link.active` |
| ok | `success.background` |
| red | `danger.background` |
| the mono face (Menlo) and the code size (12) | `mono_font.family`, `mono_font.size` |
| the 16-pixel rem | `font.size` |
| the control's radius (6) and the card's (8) | `radius`, `radius.lg` |

**Not taken.** These have no slot, and the kit's defaults stand:

- **The type scale.** The kit takes one base size and one mono size; its components size their own text from them (a Select's and an Input's text at the base, 16 pixels, where footplate's fields are 13). look.md's seven roles (question 22, title 15, section, label and body 13, meta and code 12) have no equal in the theme file. The kit has a separate `SemanticTypographyConfig`, which was not tried.
- **The control's height.** The kit's fields and buttons stand at its own medium size, about 32 pixels in the shots, which happens to be look.md's; there is no theme value for it, only a per-control `.small()` or `.large()`.
- **text accent and peer.** No slot. They are text colours a view sets itself.
- **on accent.** No slot: the kit has no control filled with the accent, so nothing stands on it.
- **The switch's on colour.** The theme has a slot for its off colour, not its on colour; the kit's default primary colour stands when on. The spike leaves it at that default.
- **The focus ring.** The kit draws one, outside the field, in `ring`; footplate draws none. The spike left it on (the theme's `focus_ring` default), so the shots show it on the field with focus.
- **The kit's own colours** for what footplate has no token for (`info`, `warning`, `chart.*`, `base.*`, the table's and the tab bar's) stand at their defaults; nothing in the spike draws them.

## 3. footplate's controls and the kit's

From `src/window/ui.rs` and `src/select.rs`, with the controls of the Agents view that the bead's Edit panel draws (`src/window/agents.rs`):

**The kit would replace:**

- `select_field`, `select_list`, `select_option` (and the floating list footplate-htf4 gave them): `Select` with `SelectState`. It floats its list, flips it upward where the window has no room under the field (the shots), scrolls it, searches it when asked (`.searchable(true)`), and walks it by the keys.
- `field` over `src/input.rs`'s `Line`: `Input` over `InputState` (and `Textarea` for `Line::editor`). The kit's has selection by the mouse and keys, undo, IME and a placeholder; `input.rs` is footplate's own text field because gpui had none.
- `step_button` (the Edit panel's At once): `NumberInput`, though in the spike it drew as a plain field with the number centred and no − and + buttons.
- `quiet_button`, `small_button`, the filled Save in `edit_shell`: `Button` with its variants (`.primary()`, `.ghost()`, `.link()`, `.danger()`), sizes, icons, a disabled state and a loading state.
- `segment` and `segmented`: `ButtonGroup` (the spike's Light and Dark).
- `checkbox` and `checkmark`: `Checkbox`.
- `switch_control` (`agents.rs`): `Switch`.
- `menu_row`, `menu_list`, `float_panel`, `dots_button` (`agents.rs`): `DropdownMenu` over `PopupMenu`, with separators, `.danger()` items, check marks, icons, submenus and key hints.
- `keys_hint`, `keys_row`: `Kbd`.
- `card_layer` and the About and Feedback cards: `Dialog`; the settings sheet: `Sheet`.
- `link_word`: `Link`.
- The tooltips of `src/window/rail.rs`: `Tooltip`.

**The kit has no equal for:**

- The glyphs drawn stroke by stroke (`glyph_canvas`, `outcome_glyph`, `track_glyph`, `lamp_glyph`, `semaphore_glyph`, `gear_glyph`, `terminal_glyph`, `bot_glyph`, `person_glyph`, `file_glyph`, `plus_glyph`, `fold_chevron`, `chevron`). The kit's icons are Lucide's, by `IconName`; the railway marks are footplate's and yardr-design's.
- `band`, the strip under the macOS title bar that nothing stands in: the kit has a `TitleBar` of its own, which draws the window's title bar for it, a different thing.
- `shorten`: a char budget for gpui 0.2.2's clipping. Whether gpui-pre's `truncate()` still clips was not tried.
- `select.rs`'s selectable message text. The kit has `TextView` with Markdown and selection (in `gpui-base`), and plugins for its Markdown, so it may take the drawing; footplate's text resolves ask and bead ids into links, copies a code block whole and copies a selection with its marks, and none of that has an equal there. Not tried.
- `send_held`, the composer's held send: a footplate state, not a control.

## 4. The kit's virtual list beside gpui's `ListState`

The chat's mail is gpui's `list` over a `ListState` (`Footplate::mail`, `src/window.rs:1198`), and the spike's 2,000 rows are the kit's `v_virtual_list` (from `gpui-base`).

- **Who knows a row's height.** `v_virtual_list` is given every row's size before it draws (`Rc<Vec<Size<Pixels>>>`) and measures nothing; a row drawn taller than its size overlaps the next. `ListState` measures each row as it comes into view and keeps the heights it has measured. Mail of any length, a picture that loads late, a text size changed: these are why the chat uses `ListState`, and `v_virtual_list` would have footplate lay out each mail's text to learn its height first.
- **Width.** `v_virtual_list` takes its width from one row it measures (the first, unless told another), so the spike's rows took the first row's width until each was told `w_full()`. `ListState` lays rows at the list's width.
- **Scrolling to a row.** `VirtualListScrollHandle::scroll_to_item(i, ScrollStrategy::Top)` can land exactly because every height is known. In the spike, asked before the first frame, it put row 1,000 at the bottom of the view, not the top (the middle shot). `ListState::scroll_to_reveal_item` and the place footplate keeps by item and offset stand on measured heights.
- **Splicing.** `ListState::splice` changes some rows and keeps the measured rest, which `sync_mail` uses on every frame. The virtual list is handed the whole vector of sizes again.
- **Overdraw.** `ListState` draws a view and more beyond it (`MAIL_OVERDRAW`). The virtual list draws the visible range alone.

For the chat the virtual list is the worse fit; for a list whose rows are fixed bands (the Agents view's, Decide's closed cards) it would serve.

## 5. Build time and size

Clean release builds, one after the other on this Mac (Apple M4, 10 cores), each in a fresh target directory, timed by `/usr/bin/time -p cargo build --release --locked -q` (the spike on Rust 1.100.1, footplate on 1.99.0):

| | Clean release build | Binary |
| --- | --- | --- |
| the spike (`spikes/gpui-kit`) | 159.8 s (448.0 s of CPU) | 28,103,056 bytes |
| footplate (main at 0762872) | 158.1 s (421.3 s of CPU) | 25,588,880 bytes |

The sizes are `ls -l` of `target/release/gpui-kit-spike` and `target/release/footplate`, neither stripped.

The spike is one small window of 543 lines; footplate's `src/` is about 213,000 lines with its tests (`find src -name '*.rs' | xargs cat | wc -l`). So the kit's tree alone (the spike is almost nothing of its own) takes as long to build from nothing as all of footplate on gpui 0.2.2, and its binary is larger than footplate's whole. footplate on the kit would carry its own code and the kit's tree, less gpui 0.2.2's; a guess, not measured: a clean build of three to four minutes and a binary of 35 to 45 MB.

## 6. Linux and Windows

**By its own claim the kit builds on Linux and on Windows.** Its default features include `x11`, its platform crate (`gpui-pre-platform`) depends on `gpui-pre-linux` (X11 and Wayland) and `gpui-pre-windows`, and it has a web target (`gpui-pre-web`) and iOS and Android crates (`gpui-pre-ios`).

Not built there, as the bead asks. A cross `cargo check --locked --target <triple>` of the spike from this Mac (Rust 1.100.1 with the two targets added) stops in a build script on each, for want of a host tool and not in the kit's code: for `x86_64-pc-windows-msvc`, gpui-pre's own `build.rs` embeds its Windows manifest with `embed_resource` (its default `windows-manifest` feature), which needs a Windows resource compiler; for `x86_64-unknown-linux-gnu`, `wayland-backend`'s build script needs `pkg-config` over a Linux system root. Nothing seen says the kit does not build on either. The Windows and Linux jobs of `.github/workflows/` are where a port finds out, natively (section 9, bead 2).

## 7. What was not tried

- Running the tests on gpui-pre (only their type check was counted, section 1).
- Fixing anything that broke, or any footplate view on the kit.
- The kit's `gpui-fast` backend (another gpui, by the kit's author), and gpui-pre's `inspector` and `hot-reload` features.
- Whether gpui-pre's Mac build needs the Metal toolchain without `runtime_shaders`.
- The kit's `SemanticThemeConfig` (typography, spacing, radius as tokens), which might take more of look.md than the theme file did.
- `TextView` for the chat's text, `Textarea` for the composer, `Dialog`, `Sheet`, `Tooltip` and `Kbd`: named in section 3 from the kit's source, not drawn.
- The kit's components at footplate's text sizes (the settings' text size), or with the focus ring off.
- Accessibility: the kit names its controls to the system (`accessibility_label`); footplate does not. Not compared.
- The Light and Dark control and the `l` and `d` keys were not pressed by a pointer or a keyboard: the shots were opened in each look by `SPIKE_LOOK`, which calls the same `Theme::change` the control does.
- Why the canvas in the Edit panel read the Model field's bounds 32 pixels below where it was drawn and hit (the spike presses 32 pixels higher for its `SPIKE_OPEN` shot; `src/main.rs` says so). Seen on macOS, not understood.

## 8. What the shots show

Five shots on the bead, each at the window's 960 by 640 (1920 by 1280 on the Retina screen):

- the spike's Edit panel with the Model list open, light and dark (`shot.sh light model`, `shot.sh dark model`): the list opens upward over the panel, since the field stands near the window's foot;
- the spike's virtual list scrolled to row 1,000 (`shot.sh light middle`);
- footplate's own Edit panel with Model open, light and dark, the shot state `agents-groups-edit-model` that footplate-htf4 added, taken by `scripts/shot-mac.sh` from htf4's branch (30613bb) built in a scratch copy, since htf4 had not landed on main when they were taken (it landed later the same day as ed31cf2).

## 9. The port plan

mckean decided the move (mail 289119). The plan is in three parts: footplate onto gpui-pre with its own controls still in place, the kit's shared controls in its place one family at a time, then the views one by one. Each bead below is meant to be one session's work; each lands with the gate green, so nothing lands half-ported.

**The gpui-pre move can land alone first, and should.** None of the 132 errors (or the test build's 218) is in how a control of footplate's is designed: they are gpui's API moving under code that draws plain `div`s, and footplate's own Select, field, buttons and switch compile on gpui-pre once those are fixed. Landing the move alone keeps what broke because gpui changed apart from what changed because the kit draws it, and makes each kit bead small. One constraint ties the two: the kit pins `gpui-pre =0.3.15` exactly, so footplate's pin is that one, and every later kit release moves gpui under footplate with it (the kit's minor releases are weekly snapshots of Zed).

The beads touch shared files (`src/window/ui.rs`, `chrome.rs`, `agents.rs`), so they land one after another, not side by side; bead 1 touches nearly every file of `src/window/` and lands best while no other footplate bead is open.

**Onto gpui-pre, footplate's controls still in place:**

1. *gpui-pre, on the Mac.* The toolchain to Rust 1.100 or later (a `rust-toolchain.toml` at the root, the gate's Mac, the CI images); `gpui = { package = "gpui-pre", version = "=0.3.15" }` and `gpui-pre-platform` for `application()`; the four feature lines that gpui 0.2.2 gave for free (objc2-app-kit, socket2); the 218 errors of section 1; `cargo test` green. Touches `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `tray.rs`, `api.rs`, `input.rs`, `select.rs` and most of `src/window/`. Needs nothing before it. Corrects the "in gpui's tree already" comments that section 1 finds wrong.
2. *gpui-pre on Linux and Windows.* The Linux and Windows jobs green: the `libc` hold reviewed, gpui-pre's Windows manifest (`windows-manifest`) beside footplate's own `build.rs`, the Linux libraries the new backend wants named in `docs/building.md`. Touches `Cargo.toml`, `build.rs`, `.github/workflows/`, `docs/building.md`, `scripts/release.sh` if the archive changes. After 1.
3. *gpui-pre, what shows.* Every shot state taken again in light and dark and laid beside main's; the 0.2.2 workarounds checked and dropped where gpui-pre no longer needs them (`ui::shorten` and `truncate()`, the debug selectors' buffers, the root text size, the macOS title bar strip). Touches `ui.rs`, `metrics.rs`, `select.rs`, `titlebar.rs`, `docs/look.md`, `AGENTS.md`. After 1.

**The kit's shared controls, one family a bead** (each also drops the helpers it replaces from `ui.rs` and says so in `docs/look.md`):

4. *The kit in, drawing nothing yet.* `gpui-kit =0.12.0` (its default features weighed: `web-threads` and the web target are of no use here), `gpui_kit::init`, the window opened through the kit's `Root` (its popovers, dialogs and menus float from it), and the theme of section 2 built from `src/theme.rs`'s `Palette` in code rather than a JSON string, following `Look::Auto`, `Light`, `Dark` and the text size setting (`font.size`). Touches `Cargo.toml`, `src/main.rs`, `theme.rs`, `window.rs`, `settings.rs`. After 1 (and 2, for the jobs).
5. *Buttons.* `Button` for `quiet_button`, `small_button`, `edit_shell`'s Cancel and Save, the cards' answer buttons and the moves; `Link` for `link_word`. Touches `ui.rs` and its callers (`asks.rs`, `waiting.rs`, `agents.rs`, `route_edit.rs`, `providers.rs`, `yards.rs`, `firstrun.rs`, `feedback.rs`, `chrome.rs`). After 4. The callers are many; split by file if one session does not hold it.
6. *Switch, checkbox, segmented.* `Switch` for `switch_control`, `Checkbox` for `checkbox` and `checkmark`, `ButtonGroup` for `segment` and `segmented`. Touches `ui.rs`, `agents.rs`, `providers.rs`, `chrome.rs` (the settings), `yards.rs`, `arrivals.rs` (the flow head's List, Board, Build). After 4.
7. *Select.* `Select` over `SelectState` for `select_field`, `select_list`, `select_option`: the Edit panel's Model and Login (`agents.rs`), Routing's group pickers (`route_edit.rs`), the Voice settings' two pickers (`chrome.rs`), the Line window's depot, flow and Served-by pickers (`line.rs`), Build's depot picker (`build.rs`). After 4. footplate-htf4 (landed as ed31cf2) gave footplate's Select its floating list and key walk; its tests say what the kit's Select must keep.
8. *Menus.* `DropdownMenu` over `PopupMenu` for `menu_row`, `menu_list`, `float_panel`, `dots_button` and `hang` (the ⋯ menus of Agent groups, Providers, Routing and Decide), and the kit's context menu for `picture_menu_layer` (`bead.rs`). `confirm_popover` and `why_panel` become `Popover`. Touches `agents.rs`, `providers.rs`, `route_edit.rs`, `decide.rs`, `bead.rs`. After 4 and 5.
9. *Single-line fields.* `Input` over `InputState` for `ui::field` over `input::Line`: the cards' words, secret (masked) and account fields and the type-back, the Edit panel's Effort and Routing's conditions, the yard and pairing forms, Feedback, the settings' fields. Touches `input.rs`, `ui.rs`, `asks.rs`, `agents.rs`, `route_edit.rs`, `yards.rs`, `chrome.rs`, `feedback.rs`, `firstrun.rs`. After 4.
10. *The composer and the long editor.* `Textarea` for the conversation's composer (an image pasted, the drafts of `src/draft.rs`, the one voice, send or stop button) and for `Line::editor` (the stage file and prompt editors of `stagefile.rs`, Build's command editor); `src/input.rs` goes. Touches `input.rs`, `bead.rs`, `rail.rs`, `stagefile.rs`, `build.rs`, `draft.rs`. After 9.
11. *Overlays and hints.* `Dialog` for `card_layer` (About, Feedback), `Tooltip` for the tooltips of `rail.rs`, `Kbd` for `keys_hint`, `keys_row` and the Agents and Decide key bars. Touches `ui.rs`, `chrome.rs`, `rail.rs`, `feedback.rs`, `agents.rs`, `decide.rs`. After 4.

**The views, one by one** (each takes the kit's spacing and the controls above throughout, removes what it drew for itself, changes nothing it says or does, and takes its shots again):

12. *Agents*: `agents.rs`, `providers.rs`, `route_edit.rs`. After 5 to 9 and 11.
13. *Decide*: `decide.rs`, `asks.rs`, `ask.rs`, `waiting.rs`. After 5 to 9 and 11.
14. *Settings, yards, first run, Feedback*: the settings parts of `chrome.rs`, `yards.rs`, `firstrun.rs`, `feedback.rs`. After 5, 6, 7, 9 and 11.
15. *Chat and the shell*: `bead.rs`, `rail.rs`, the rail and lists of `chrome.rs`. After 10 and 11. `select.rs`'s message text stays footplate's (section 3); whether the kit's `TextView` takes it is a bead of its own after this one, if at all.
16. *Lines and the timetable*: `arrivals.rs`, `line.rs`, `panel.rs`, `context.rs`. After 5 to 9.
17. *Build*: `build.rs`, `stagefile.rs`. After 7 and 10. The last bead also deletes `spikes/gpui-kit/` and its paragraph in `AGENTS.md`.

`screen.rs` (a session's terminal, drawn as the terminal draws) and the stroked railway glyphs stay footplate's throughout.

The port landed, 6 December 2026: bead 17 (footplate-kwa0) drew Build and the stage file editor with the kit and deleted `spikes/gpui-kit/`, so the paths to it above name what is gone.
