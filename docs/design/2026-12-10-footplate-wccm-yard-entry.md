# A Yard entry in the rail, and a Settings that holds only the app's

Design footplate-wccm, proposed 2026-12-10. A proposal as it was decided on, not a description of what the code does today; the decision is on the bead.

Design for bead footplate-wccm (flow `design.design`, stage `draft`). A yard is one installation of yardr, with its beads, its crew and its depots. footplate is the yard's native window, written in Rust on gpui, and footplate-ios and footplate-android are its twins on phones. The window shows one yard at a time out of the several it knows. The rail is the 64-pixel column at its left edge. From the top it holds the open yard's chip (the first two letters of the yard's name, on its colour), the three mode tiles Crew, Decide and Lines, and at the foot the word Agents, the word Feedback where a build offers it, and Settings. A mode is one of those three lists of work. The operator is the user who runs a yard, and every other user is a member. A yard of this machine is near, because the window reaches it by its socket. A yard at an address is far, whether it was paired with a code or is hosted behind the edge, the service yardr runs in front of hosted yards. A provider is who supplies the model an agent runs on, such as Anthropic or OpenAI. An agent group is a set of agents that serve a stage, and a route says which group takes a bead. The yardmaster is the crew member that coordinates the yard. A shell card asks the operator to approve one shell command on the yard's machine, and the Shell cards switch is the yard's setting that lets the yardmaster file one. See `docs/glossary.md` in the yardr repository for the rest of yardr's words.

The sketches in this document are in `2026-12-10-footplate-wccm-yard-entry/`, each in light and dark, drawn from yardr-design's tokens and its footplate-window kit. `mock.html` there draws any frame at 1280 by 800 (`mock.html?f=yard&t=dark`). The rows, beads and yards in them are made up. The words of the controls are the window's.

## 1. The question

mckean, by mail on 10 December 2026, after the Shell cards row landed in the settings (footplate-m274): "the settings in footplate show the settings for footplate, but then it also shows a setting per yard. Maybe we need to find a nice way to draw a distinction." He asked for an entry "right above the settings in the bottom left", for the agent settings. The yardmaster proposed naming it Yard and moving Agents & you, Shell cards and Connection into it, and mckean answered "sounds good, providers and all that will be in there."

The bead puts six questions. Which rows of Settings are the app's and which are the yard's, read from the code. What the Yard entry holds, and in what order. How it says which yard it is about, and what it shows a person who is no operator. What it is called and drawn as. Which keys and links change. What the phones do.

## 2. What exists today

### 2.1 The rail already has an entry for the yard, called Agents

`Footplate::rail` (`src/window/chrome.rs`) draws the foot of the rail. From the top it holds the Agents tile, the Feedback tile and the Settings tile. Agents and Feedback are a word alone at 10 pixels, with no glyph. Settings is a gear with its label. `agents_tile` (`src/window/agents.rs`) draws Agents, and the rail draws it only where `Model::providers_offered` is true, which means the window runs as the yard's operator and the yard serves the Providers call. It carries a small accent dot where something needs the person: a lost sign-in, a used-up usage window, an agent that lists no models. It is dimmed and inert while the yard is away. A word tile takes 29 pixels of the foot (`RAIL_WORD_TILE`), and the window's least height is 360 plus those 29, 389 (`WINDOW_MIN_H` in `src/window/metrics.rs`).

The tile opens the Agents view, one sheet that stands where the conversation is (`agents_open`, `agents_shown`, `toggle_agents`). It has a list column of three entries, Providers, Agent groups and Routing (`AgentsEntry`, `agents_list`), and the chosen entry's pane beside it, out to the window's right edge (`talk_agents`). Providers holds each provider's usage windows and the steps that sign a harness in or out. Agent groups holds a band for each group, with a switch that pauses it. Routing holds each route's chain of groups. All of it is read from the open yard and all of it is the operator's. The view is configuration and no mode of work, and docs/window.md says why it stands apart: "The settings are across yards and this is one yard's, so it stands apart from them, and the two never stand together." Opening one sheet shuts the other, and esc shuts either. No key opens the Agents view. Only a click on its tile does, and `tab` and `shift+tab` act inside it.

The Providers page is `src/window/providers.rs`. Its Install and Sign in steps file a card that is answered in Decide (`Model::provider_step`), and Remove sign-in asks first in a popover. None of it is in Settings.

The design behind this view, yardr-design-8c80, calls it "Agents" as the top-level view, and mckean picked its direction (built as footplate-ece2). On 1 December he asked that it be laid out like the other views, a list on the left and the content beside it, and not like a settings overlay (footplate-e84s). So footplate already makes the split mckean now asks for, in one place. The yard's providers, groups and routes stand in a view of their own. What is left in Settings is a mix.

### 2.2 The Settings sheet, row by row

`Footplate::talk_settings` (`src/window/chrome.rs`) draws the sheet, which `cmd+,` or the gear opens. Eight sections stand in its list at the left (`Section::ALL` in `src/settings.rs`). The open section's rows stand beside it, and the foot names the file the settings are kept in. The sections are This window, Appearance, Notifications, Yards, Agents & you, Connection, Voice and Telemetry. Telemetry is listed only for the operator on a yard that serves it. The window remembers the open section in `settings.json` (`Settings.section`). A file that names a section that no longer exists opens the first one (`From<String> for Section`, held by the test `a_file_naming_a_section_that_is_gone_opens_the_first_and_reads_on`).

The table reads every row from the code. The third column says where the row's value lives. The last says whose it is, by the test mckean's words suggest: open another yard (`cmd+2`) and see whether the row changes. What stays the same is the app's, and what changes is the yard's.

| Section | Row | What it keeps or calls | Whose |
| --- | --- | --- | --- |
| This window | text size | `settings.text` | app |
| | menu bar or tray item, and its mark (not on Windows) | `settings.menu_bar`, `settings.tray` | app |
| | about footplate | opens the About card, which shows footplate's version and runs `yardr --version` on this machine | app |
| Appearance | light or dark | `settings.look` | app |
| Notifications | off or on, and the kinds: mail, decisions, the yard's notices | one `settings.notifications` for the whole window. `notify::Burst` takes in the news of every yard the window follows, and the permission is the system's | app |
| Yards | the list, the three add buttons, each card's Open and its ⋯ menu (pair again, rename, remove, sign in again) | `settings.yards` and `settings.open`, with each yard's token file beside the settings file | app |
| | start at login, on the open yard's card where the yard is of this machine | runs `yardr up --login` or `yardr daemon uninstall` on that yard's home (`set_login`) and reads the answer from `yardr status`. Nothing goes to `settings.json` | yard |
| Agents & you | how agents work with you, and the line about you | `yardr settings get` and `yardr settings set operator_style operator_note` on the yard's home (`Yardr::operator`, `set_operator` in `src/setup.rs`). At an address the section only says where they are changed | yard |
| | Shell cards | read from the `Settings` call as `shell_cards`, turned by `SetSwitch` for the operator (`src/window/shellcards.rs`). At an address it shows the state and says where it is changed | yard |
| Connection | web view of {yard}, run base of {yard} | `web_view` and `run_base` on the open yard's entry in `settings.yards` (`view_setting`, `run_setting`). No call to the yard | yard, kept on this machine |
| Voice | voice on or off, the key, the voice, the microphone, the idle limit | `settings.voice`, `voice_name`, `voice_microphone`, `voice_idle`, and the key in `voice.key` beside the settings file. A session talks to OpenAI | app |
| Telemetry (footplate-fwrg) | the switch, the install id, the next payload | `TelemetryShow` and `TelemetrySet`, for the operator, where the yard serves them to this window | yard |

The table shows four things.

Notifications does not split. Its three kinds name things a yard sends, but one switch governs them for every yard, nothing is kept per yard, and docs/window.md says footplate's notifications "are this window's alone". The yard has its own telling for a phone (`yardr user set <user> notify=pushover`), which footplate does not show.

Yards splits in one row. The list of yards is the app's address book, and it exists before any yard opens. Start at login is the open yard's: it installs a service for that yard's home and shows only on the open yard's card.

Connection is the row where storage and subject disagree. Its two values sit in footplate's own file, like the text size, but each means something for one yard only, and the Connection section names the yard in both of its titles. The bead's own test, what is kept locally against what is read from or written to the yard, would call it the app's. mckean's words and the switch-yards test call it the yard's, and he accepted the move. This design follows him.

Three rows already say which yard they are about, because a sheet that is across yards had to: "web view of {yard}", "run base of {yard}" and "telemetry of {yard}", and the Shell cards row at an address says "Changed on {yard}". The Yard view can say it once, in a head.

### 2.3 The word Yard is already in the window

The status row at the head of each list column says "Yard running" or "Yard stopped" (`switch_state` in `src/window/yards.rs`). The Crew list ends in a row called "Yard log" (`YARD_LOG`). The cheatsheet calls that row "the yard row" (`KeysView::Yard`). Decide's list ends, for the operator, in a group headed "Yard" (`YARD_GROUP` in `src/window/asks.rs`) with three rows: Grants, Teammates and Pair a phone. Those three are the yard's own as well. Grants lists which source may call what on the yard, Teammates lists its users and their invitations, and Pair a phone opens a pairing for a new device of the operator's own user. They stand in Decide, where the cards that Invite and Remove file are answered. This document does not move them (section 4), but the name collides with the rail's, and question 2 of section 5 asks what to do about it.

### 2.4 What points at the sections that would move

In the window's words, five sentences in `src/window/bead.rs` tell a person to set a yard's web view "in the settings" or "in Settings, Connection, "web view of {yard}"": the `VIEW_REFUSED` constant, `note_view_sentence` (two sentences) and the two "page unset" rows. One sentence in `src/window/firstrun.rs` says the line about you can be changed "later, in the settings."

In the docs, docs/window.md has the Settings list and the Agents section. docs/yards.md names the Agents & you and Telemetry sections in its `SetSwitch` and `TelemetryShow` rows, says of each yard's web view "Each yard has its own, set in the settings", and puts start at login "on the open yard's card in the settings". docs/building.md and the shot scripts (`scripts/shot-linux.sh`, `scripts/shot-mac.sh`, `scripts/test-shot-*.sh`) list the screenshot states `settings-agents`, `settings-shell-cards` with its variants, `settings-connection` with its variant, and `settings-telemetry` with its variant. The layout paragraphs of AGENTS.md describe where each lives.

In the tests, 72 lines of `src/window.rs` mention `settings section`, the selector each section's row carries, and 33 lines across `src/` name `Section::Agents`, `Section::Connection` or `Section::Telemetry`.

In the keys, `cmd+,` is `OpenSettings` (`bind_keys` in `src/window.rs`) and the "Settings…" item of the Mac application menu (`src/main.rs`). The cheatsheet lists it as "the settings, and what was open again" (`keys_for` in `src/window/keys.rs`).

Nothing outside the repository opens a section. footplate has no URL scheme, and the one command-line flag it reads is `--version`. A clicked notification opens a conversation or a card. The only outside mentions are design records that say "footplate's settings" in words, such as section 3.1 of yardr's design yardr-dstz. Those stay as they are written.

### 2.5 The phones

footplate-ios has no settings screen. Its yard switch is a sheet (`YardSwitchView`, opened from the head of each place) that lists the yards and, under them, Pair another yard, Rename this yard and Forget this yard, which act on the selected yard. footplate-ios-m49h, still open, puts the Shell cards row in that sheet under Rename and Forget. Its text says that list "is where per-yard choices already stand."

footplate-android has a Settings screen and a yard switch. `SettingsScreen` opens from the gear at the end of a conversation's head and holds the phone's own choices only: voice on or off, what hears a dictation, whether answers are read aloud, the idle limit and the OpenAI key. The yard switch is a bottom sheet from the head (`InboxScreen`) with the yard rows, Pair another yard, Rename this yard, Forget this yard and the version. footplate-android-a72a, being built now, plans to put the Shell cards row in `SettingsScreen`, with the section's head naming the yard because "the page is otherwise the phone's" (its plan note).

## 3. The proposal

The smallest version: the rail's Agents entry becomes the Yard entry, and what Settings holds of the open yard moves into its list. There is no second tile and no new kind of sheet, and the yard sees no new call. The Agents view as it stands carries all of it. What is new is its name, a head that says which yard it is about, a rule for which entries it lists for a given window, four more entries, and a key.

The six questions are answered here as follows. Question 1 by the table in section 2.2 and the rule in 3.1. Question 2 in 3.1 and 3.3. Question 3 in 3.4. Question 4 in 3.2, with the other name in section 5. Question 5 in 3.6. Question 6 in 3.7.

### 3.1 The split

A row belongs to Settings if it reads the same whichever yard is open. It belongs to the Yard if it changes with the open yard. Where it is kept does not decide it: the web view address sits in footplate's file and is still the yard's.

By the table in section 2.2, Settings keeps five sections: This window, Appearance, Notifications, Yards and Voice. The Yard holds seven entries: the three it has now, then Agents & you with the Shell cards row, Connection, Telemetry and Start at login.

Yards stays in Settings as the list of yards the window knows. Add, open, rename, remove, pair again and sign in again act on entries of that list, which the app owns. One row leaves it, start at login. After the move a yard's card holds its name, its kind, how it is reached, its state and what waits in it, and nothing that is a setting of the yard.

### 3.2 The rail

The Yard tile is the Agents tile with a new word. It stays a word alone, with the same dot where Providers needs the person. Its tooltip says how many need the person, as the Agents tooltip does, and names the key. It takes the same 29 pixels, so the window's least height stays 389.

It stands directly above Settings, with Feedback above it. Today Agents stands above Feedback, so when Feedback is offered the entry is not right above the settings, which is where mckean put it. Feedback opens a form and is no place, so it floats above the two places. Figure 1 shows the window with the tile, and figure 2 draws the foot as it is and as proposed, with and without Feedback.

| Light | Dark |
| --- | --- |
| ![Figure 1, light: Decide open, the Yard tile with its dot above Settings](2026-12-10-footplate-wccm-yard-entry/rail-light.png) | ![Figure 1, dark](2026-12-10-footplate-wccm-yard-entry/rail-dark.png) |
| ![Figure 2, light: the rail's foot today and proposed, at twice the size](2026-12-10-footplate-wccm-yard-entry/foot-light.png) | ![Figure 2, dark](2026-12-10-footplate-wccm-yard-entry/foot-dark.png) |

The tile has no glyph. A glyph tile is about 60 pixels of the foot against 29 for a word, because the glyph is 28 pixels and the label, padding and gaps come on top. That would raise the window's least height from 389 to about 421, and it would need a new drawing in `src/window/ui.rs`. If a glyph is wanted later, yardr-design has a yard pictogram (`assets/pictograms/track-plan/yard.svg`).

The tile stands for every window that has a yard open, and while that yard is away. Today it stands only for an operator on a yard that serves Providers. Connection is every window's, and without this a member could not reach it. While no yard is open, as on the first-run screen, there is no tile.

### 3.3 The view

The Yard view is the Agents view. It keeps the same sheet, the same 220-pixel list column and pane, the same `AGENTS_CONTEXT` keys, the same rule that it and Settings never stand together, and the entry shown, which is kept for the run of the window and not written to disk. Providers, Agent groups and Routing stay as they are. Four entries join them, in this order.

| Entry | Comes from | Listed for | Count line under its name |
| --- | --- | --- | --- |
| Providers | the Agents view | an operator, where the yard serves it | as today: `5 in use · 2 need you`, with the accent dot |
| Agent groups | the Agents view | the same | as today: `17 groups · 5 paused` |
| Routing | the Agents view | the same | as today: `the yard default · 9 routes` |
| Agents & you | Settings, Agents & you | every window | the style and the Shell cards state: `Show me · shell cards off` |
| Connection | Settings, Connection | every window | `web view · default`, or `web view not set` |
| Telemetry | Settings, Telemetry | an operator, where the yard serves it to this window | `off` or `on` |
| Start at login | Settings, the open yard's card | a yard of this machine, on a system with a service manager | `off` or `on` |

The order follows what each entry is about. The yard's agents come first, as they do now, and Agents & you follows because it is about the same agents. After them come the yard's address, its consent switch and its service. A window's list is this order with the entries it cannot use left out.

A moved entry keeps what its section drew: the same rows, words, controls and states, including Save and the reset links, the Shell cards popover and its refusal words. The pane head's title takes the place of the section's name line. Figure 3 shows Agents & you in its new place. Question 4 of section 5 asks whether to redraw the moved rows as bands at the same time, and the sketch shows them as they are drawn today.

| Light | Dark |
| --- | --- |
| ![Figure 3, light: the Yard view on Agents & you, an operator on a yard of this machine](2026-12-10-footplate-wccm-yard-entry/yard-light.png) | ![Figure 3, dark](2026-12-10-footplate-wccm-yard-entry/yard-dark.png) |

### 3.4 Which yard it is about, and what a person who is no operator sees

The list column starts, under the status row, with a head for the open yard. It has a dot in the yard's colour (the one the chip and the switcher's rows use, `yard_color`), the yard's name as the switcher lists it (`which_yard_short`), and under that how the yard is reached (`yard_reach`: "by this run's socket", or its address with the account signed in). A window that is not the operator's gets a third line, "you are not its operator". The head has no control. Settings has no such head, since it is across yards, so the head is what tells a person the two apart at a glance. The rows below it keep the words they have.

A window lists an entry when at least one of its rows is drawn for that window, which is how Telemetry is listed today. Rows keep the conditions they have.

| The window | Listed |
| --- | --- |
| operator, yard of this machine, running | all seven entries |
| operator, yard at an address | the first six, where the yard serves them. Agents & you shows its sentence, and the Shell cards row shows its state and where it is changed |
| operator, hosted yard | the same without Telemetry, which the yard serves to no request down the link |
| member | Agents & you, which says "Set by the operator on {yard}." and where those settings are changed, and Connection |
| any window, the yard away | the entries that need no answer from the yard: Agents & you (read through yardr on the yard's home, or its sentence), Connection and Start at login |

The Shell cards row is not drawn for a member (`shell_cards_offered` is `is_operator`), and not while the yard is away. A read-only row says what a person can do about it, in the words it has today. At an address, Agents & you says "Set by the operator on airy. They are changed on that machine, with yardr settings set." and Shell cards says "Changed on airy, with yardr settings set shell_cards." Figures 4 and 5 draw the two cases.

| Light | Dark |
| --- | --- |
| ![Figure 4, light: a yard at an address, the person its operator](2026-12-10-footplate-wccm-yard-entry/far-light.png) | ![Figure 4, dark](2026-12-10-footplate-wccm-yard-entry/far-dark.png) |
| ![Figure 5, light: a hosted member yard, on Connection](2026-12-10-footplate-wccm-yard-entry/member-light.png) | ![Figure 5, dark](2026-12-10-footplate-wccm-yard-entry/member-dark.png) |

The Providers, Agent groups, Routing and Telemetry entries and the Shell cards row need the yard's answer, and `agents_shown` already refuses to draw them while the yard is away. They stay out of the list then. The three entries that stay are reachable in Settings today while a yard is stopped, and the move must not take that away. If the open entry drops out of the list, the view shows the first one that is left. When the yard answers again the whole list returns.

### 3.5 Settings after the move

Settings keeps five sections, in the order This window, Appearance, Notifications, Yards and Voice. Nothing in it changes with the open yard. The Yards section keeps its help line, its cards and its add buttons, and a card no longer carries start at login. The foot is unchanged. `Section` has five variants, and a settings file that names `agents`, `connection` or `telemetry` opens This window, as a file that names the long-gone crew section does today.

| Light | Dark |
| --- | --- |
| ![Figure 6, light: Settings after the move, on Yards](2026-12-10-footplate-wccm-yard-entry/settings-light.png) | ![Figure 6, dark](2026-12-10-footplate-wccm-yard-entry/settings-dark.png) |

### 3.6 Keys and links

`cmd+,` still opens Settings. It is the key macOS gives an application's preferences, and the application menu's "Settings…" item stays. The cheatsheet row stays.

`cmd+shift+y`, which is `ctrl+shift+y` elsewhere, opens the Yard view and shuts it again. `cmd+y` lists the yards, so the shifted key is the open yard's own. Neither the window nor the kit binds it. The cheatsheet gains a row, "the yard, and what was open again", the tile's tooltip names the key, and the view's cheatsheet title becomes "Yard". Opening one sheet shuts the other, as it does today, and esc and tab act as they do. The footplate-screen skill asks that every act have a key, and the Agents view has none now.

The sentences that point at a moved section name the Yard and the entry:

- `this yard's web view is not set: set it in Yard, Connection, "web view of {yard}"`
- `the web view is behind a login: save the yard's browser address in Yard, Connection, "web view of {yard}"`
- the sentences in `VIEW_REFUSED` and the two "page unset" rows, which say "in the settings" now, end "in Yard, Connection" with no quoted title
- `You can change this and the line about you later, in Yard, under Agents & you.`

They stay words. A sentence that is only a jump to another view is the kind of control docs/look.md rules out.

The docs and the screenshot states follow. docs/window.md loses three items from its Settings list and gains the entries in its Agents section, renamed Yard. docs/yards.md's rows and its start-at-login paragraph name the Yard view. The states become `yard-agents-you`, `yard-shell-cards` with its variants, `yard-connection` with its variant and `yard-telemetry` with its variant, with no alias for the old names, since a state name is a builder's tool and no interface. A `section` of `agents`, `connection` or `telemetry` in an existing settings file needs no migration, for the reason in 3.5.

### 3.7 The phones

Both phones already keep the actions that are one yard's apart from the phone's own choices, so the split costs them little.

footplate-ios keeps its yard sheet and adds no screen. The sheet is the per-yard place, and footplate-ios-m49h puts the Shell cards row there as written. The phone has no setting of its own that would need a Settings.

footplate-android keeps both screens. `SettingsScreen` holds the phone's own choices only, and it should stay that way. The Shell cards row belongs in the yard sheet, beside Rename this yard and Forget this yard, for the selected yard when the device is its operator's. footplate-android-a72a plans it in `SettingsScreen`. Only the part of that plan that places the row changes. Its wire, model, demo and gate work does not depend on where the row stands. Moving the row from `SettingsScreen` and `MainActivity` into the sheet in `InboxScreen` is about 55 lines added and 45 removed in Kotlin, with a shot test that moves with it. If a72a lands in `SettingsScreen` first, a later bead moves the row for the same price (bead 7). Question 3 of section 5 asks which order to take.

Neither phone gets a Yard screen. A phone has no list column, and it has one yard row. When a phone gains a second row of the yard's (a web view address, say), the rows go in the same sheet under a head that names the yard.

### 3.8 What a person types and sees

Pressing the word Yard at the foot of the rail, or `cmd+shift+y`, opens the view on the entry last shown in this run of the window. That is Providers the first time, or the first entry listed where the window has no Providers.

To change where a note's pages open, a person presses Yard, then Connection, types the address under "web view of this machine" and presses Enter. A note whose page has no web view says `this yard's web view is not set: set it in Yard, Connection, "web view of this machine"`.

To change how agents work with them, they press Yard, then Agents & you. To turn the Shell cards switch on, they press its switch there and answer the popover, as they do now.

`cmd+,` opens Settings with five sections, and none of them names a yard.

## 4. Left out

Grants, Teammates and Pair a phone stay in Decide. They are the yard's own too, but moving them touches Decide's list, its selection and keys, the Invite form and the cards Invite and Remove file, and that needs its own sizing. Question 2 of section 5 asks what to do about the shared name.

Redrawing the moved rows as bands, with their help lines in tooltips, is bead 6 and question 4. The move changes where the rows stand and not how they are drawn.

A glyph for the tile is left out for the cost in 3.2.

An item for the Yard in the Mac application menu is left out. The menu is the app's, and the Yard has its tile and its key.

A mute for one yard's notifications, or any other new setting, is left out. The bead asks for a move and a name, and nothing here adds a row that does not exist.

Moving rename, pair again, remove and sign in again from a yard's card into the Yard view is left out. Those are changes to the app's list of yards, not settings of one yard, and the list stays in Settings.

A migration of `settings.json` is left out, for the reason in 3.5.

A change on the yard is left out. No call is added or changed, and `docs/yards.md` gains no row.

Windows needs no special case. Its yards are all far, so Start at login never lists there and Agents & you shows its sentence.

Renaming the internal `agents_*` names is left to the builders. Bead 1 keeps the selectors and fields so the tests that click them do not change. Bead 2 renames `AgentsEntry` to `YardEntry` where its variants stop being about agents, and bead 3 renames the five `agents_*` fields of the Agents & you section, which already collide with the Agents view's own.

## 5. Open questions

1. **What the entry is called.**

   Option A is Yard, as drawn. It says what the entry holds now that three of its seven entries are not about agents. Its cost is that the word is already in the window: the chip, the status row's "Yard running", the Yard log and Decide's Yard group, so a person will sometimes ask which Yard is meant. The rename touches the tile's word and tooltip, the docs and the cheatsheet title, and nothing else if the selectors stay.

   Option B is Agents, mckean's word, which the tile, docs/window.md, the tests and the shot states already use. Four of the seven entries are about agents, and a person who looks for a provider's sign-in already looks there. Its cost is that Connection, Telemetry and Start at login are not about agents, so a person who wants the web view address would not look under that word, and "Agents & you" inside "Agents" says it twice. The yardmaster's objection is that Crew, the rail's first mode, is already where the agents are. Crew lists the people and agents a person talks to, and Agents shows how they run. The rail has carried both words since the Agents view landed.

   Option C is This yard. It says outright that the entry is about the open yard and Settings is not, and it avoids the bare noun. Nine characters nearly fill the 52-pixel tile at the 10-pixel label, which makes it the longest word the foot would carry, and it reads as a fragment beside Feedback and Settings.

   I would take A. The entry's job is to be the yard's counterpart to Settings, and the word that names that is the one the rail's chip already stands for. The collision in the window is real but mild: the other Yards are rows and heads inside a view, and this one is a place.

2. **What to do about Decide's Yard group.**

   Option A is to leave it for now and move Grants, Teammates and Pair a phone later as their own piece of work. Nothing changes today, and for a while two places are called Yard. A person who looks for Teammates under the rail's Yard will not find it there.

   Option B is to leave the rows and rename the group's head. Its cost is a word to choose that yardr-design has not given. The best I have is "Access", and I would not pick it on my own. The rename would also be wasted work if the rows move later.

   Option C is to move the three rows into the Yard view now, as three more entries for the operator, so the list grows to ten. It is the largest piece of work in this design. The rows are Decide's today, with their own selection, key contexts (`KeysView::Grants`, `Teammates`, `Pairing`), counts, the Invite form in `src/window/invite.rs` and the cards Invite and Remove file in Decide.

   I would take A now and file C as a design of its own once the Yard view is in use. C is where this should end, because the Yard is where an operator looks for what belongs to the yard. But it needs its own sizing, and a rename now would be thrown away by it.

3. **Which order to take on Android.**

   Option A is to let footplate-android-a72a land with the row in `SettingsScreen` as planned and move it afterwards with bead 7. For as long as that takes, the phone's Settings holds one row of the yard's under a head that names the yard, and the move is paid for once more.

   Option B is for the yardmaster to note on a72a now that the row goes in the yard sheet. Its plan was written for `SettingsScreen`, so its screen, wiring and shot test change shape before they are built. Its wire, model, demo and gate work does not change.

   Option C is to keep the row in `SettingsScreen` for good and name the yard in its head. Android's Settings then stops being the phone's alone, which is the mix mckean saw on the desktop.

   I would take B if this design is decided before a72a reaches review, and A after that. Both beat C.

4. **How the moved rows are drawn.**

   Option A is to move them as they are drawn today and redraw them later in bead 6. For a while the Yard view mixes bands (Providers, Agent groups, Routing) with the settings' rows, a name over a help line over its controls. The sketches draw that state, and each move stays easy to review against "this moved and nothing else changed".

   Option B is to redraw each page as it moves, as bands with the help lines in tooltips, as docs/look.md's "What every screen shares" asks. The view is then uniform sooner. Each move bead grows by a redraw, and a reviewer has to separate a move from a change of look in the same diff.

   Option C is never to redraw them. The rows stay as settings rows in a pane. docs/look.md says a screen not built to its rules follows them at its next change, and this would break that in a view that is new.

   I would take A.

## 6. The beads it would become

Seven beads, in the order they would land. Beads 1 to 5 are footplate's desktop, each a small step that leaves the window whole. Bead 6 depends on question 4 and bead 7 on question 3. Beads 2 to 5 touch the same enum and the same sheet, so they land one after another and not side by side. The line counts are estimates read off the sizes of the functions that move, and most of the product lines in beads 2 to 5 are moved code, counted once where it is added and once where it goes. The builder restates them from the numstat.

**1. footplate: name the rail's entry Yard, put it above Settings, give it a key and a head.**

Goal: the Agents tile says Yard, stands directly above Settings with Feedback above it, and opens and shuts on `cmd+shift+y`. The view's list column starts with the yard head. Nothing moves yet, and the tile still stands only for an operator on a yard that serves Providers.

Where to look: `agents_tile` and its `tip` in `src/window/agents.rs`. The foot of `Footplate::rail` in `src/window/chrome.rs`, where the order is set. `OpenSettings` as the pattern for a new action in the action list, `bind_keys` and the `on_app_action` lines of `src/window.rs`. `keys_for`, `KeysView::Agents` and its `name` in `src/window/keys.rs`. `which_yard_short` and `yard_reach` in `src/window/yards.rs`, and `yard_color` in `src/theme.rs`, for the head. `agents_list` for where the head goes. docs/window.md (the Agents section), docs/look.md (the rail's measures), AGENTS.md, and the rail, foot and yard sketches.

Done when: the tile's word and tooltip say Yard, and the tooltip names the key. With and without Feedback, Yard stands directly above Settings and a window test on bounds says so. The existing narrowest-window test passes unchanged, so `WINDOW_MIN_H` is still 389. `cmd+shift+y` opens the view and shuts it, `cmd+,` while it shows opens Settings and shuts the view, and esc shuts it. The head draws the dot, the name and the reach for a near yard, a paired yard and a hosted member yard, and its words, third line included, are a plain function tested for each. The docs say Yard, and the selectors and `agents_*` fields stay as they are. `.yardr/test` passes, and the note carries the rail and yard shots in light and dark.

Depends on nothing. Lines: about +110 −20 product Rust, +120 −10 tests, +45 −35 docs.

**2. footplate: the Yard stands for every window and lists what the window can use now, and Connection moves in.**

Goal: every window with a yard open has the tile. The list lists an entry when the window can use it now, by the table in 3.4, and the open entry falls back to the first listed. Connection is the first entry moved. Its two rows stand under it with all their words and controls, Settings loses its Connection section, and the sentences that name it say Yard, Connection.

Where to look: `providers_offered` in `src/model.rs`. `agents_shown`, `toggle_agents`, `agents_list`, `AgentsEntry` and `talk_agents` in `src/window/agents.rs`. `view_setting`, `run_setting`, `submit_view`, `submit_run`, `usual_view`, `usual_run` and the part of `Footplate::set` that sets the fields again when the yard's address moves, in `src/window/chrome.rs`. `Section` and `Section::ALL` in `src/settings.rs`, and the arms of `talk_settings`. The key context chosen in `render` in `src/window.rs`: a page with a text field must take `CONTEXT` and not `AGENTS_CONTEXT`, as the settings do. The five sentences in `src/window/bead.rs`. `shot_section` in `src/window/chrome.rs`, `src/shot.rs` and the shot lists in `scripts/`. A new `src/window/yard.rs` for the head, the listing rule and the moved pages, with its entry in AGENTS.md. Rename `AgentsEntry` to `YardEntry` here.

Done when: a window whose yard names another operator has the tile, with Agents & you's sentence and Connection listed and none of the operator's entries. With the yard away the tile is live, the list holds the entries that need no answer, and the view falls to the first of them where its own went. Connection behaves as it did: the address fields, Save on Enter, the reset links, the probe and the "in effect" lines, the edge-address refusal words and the line for the one yard the environment names. The existing tests move from clicking `settings section connection` to opening the Yard view. Settings lists This window, Appearance, Notifications, Yards, Agents & you, Voice and Telemetry, and a file whose `section` is `connection` opens This window (extend the test named in 2.2). The five sentences say "Yard, Connection". The states `yard-connection` and `yard-connection-edge` replace `settings-connection` and `settings-connection-edge` in the code, the scripts and docs/building.md. `.yardr/test` passes, and the note carries a member's Yard and the Connection entry in light and dark.

Depends on bead 1. Lines: about +330 −240 product Rust, +170 −90 tests, +40 −30 docs, +30 −30 other (the scripts).

**3. footplate: Agents & you and Shell cards move in.**

Goal: Agents & you is the fourth entry with its rows as they are and the Shell cards row under them. Settings loses its section, and the first-run sentence says where the line about you is now.

Where to look: `agents_setting`, `read_agents`, `save_agents`, `agents_retry` and `agents_reset` in `src/window/yards.rs`. `read_agents` returns unless the settings are open, and `toggle_settings` is what asks for it today, so the Yard view must ask when it opens. `shell_cards_row` in `src/window/shellcards.rs`. The `agents_style`, `agents_about`, `agents_busy`, `agents_read` and `agents_said` fields in `src/window.rs`, to rename `operator_*`. The sentence at `src/window/firstrun.rs` that says "in the settings". `Section::Agents` and the states `settings-agents`, `settings-shell-cards`, `-confirm`, `-on` and `-old`. The key context, as in bead 2.

Done when: Agents & you is listed for every window. On a yard of this machine its style buttons, its "about you" field and Save behave as before: yardr is asked only when the entry shows, "asking yardr how agents work with you…" stands while it reads, and "try again" where yardr could not be read. At an address and for a member it is the read-only sentence. The Shell cards row keeps every behaviour `shell_cards_switch_asks_before_on_and_turns_off_at_once` holds, is absent for a member, and is not drawn while the yard is away. Typing a space, `n`, `g` and `.` in the "about you" field types them. The first-run sentence reads "You can change this and the line about you later, in Yard, under Agents & you." The states become `yard-agents-you` and `yard-shell-cards` with their variants. `.yardr/test` passes, and the note carries the entry off, with the confirm open, on and with an old yard, at 1280 by 800 in light and dark, as footplate-m274's did.

Depends on bead 2. Lines: about +150 −130 product Rust, +90 −60 tests, +25 −20 docs, +15 −15 other.

**4. footplate: Telemetry moves in.**

Goal: Telemetry is the sixth entry, for the operator where the yard serves it, and Settings loses its section.

Where to look: `telemetry_setting`, `telemetry_turn`, `telemetry_retry`, `telemetry_copy`, `telemetry_offered` and `telemetry_page_url` in `src/window/chrome.rs`. `view_probe`, which the read-only sentence's Open needs when the entry shows, as `toggle_settings` and `pick_section` ask for it today. `telemetry_reset` in `src/window/yards.rs`. `Section::Telemetry`, and the arm of `talk_settings` that shows This window for a kept-open Telemetry that is not offered. The states `settings-telemetry` and `settings-telemetry-off`.

Done when: the three cases footplate-fwrg tested (direct, Set refused, both refused) show as before in the Yard view. The entry is absent for a member, for a yard without the calls and while the yard is away. A file whose `section` is `telemetry` opens This window. docs/yards.md's `TelemetryShow` row names the Yard view. `.yardr/test` passes, and the note carries the entry off and on in light and dark.

Depends on bead 3. Lines: about +230 −210 product Rust, +80 −60 tests, +20 −15 docs, +10 −10 other.

**5. footplate: Start at login moves in.**

Goal: Start at login is the last entry, for a yard of this machine on a system with a service manager, and the open yard's card in Settings no longer carries it.

Where to look: `login_card`, `login_help`, `set_login` and `switch_note` in `src/window/yards.rs`, and `yard_card` where the card calls it. `SwitchFor` and `switch_status`. docs/yards.md, "Starting and stopping the yard".

Done when: the switch, its help line and its faint note behave as before, including `up --login`, `daemon uninstall` and starting the yard again where removing the service stopped it. The card holds no switch. A far yard and Windows have no entry, and it stays while a near yard is away. docs/yards.md puts the switch in the Yard view. `.yardr/test` passes, and the note carries the entry on and off and the Yards card without it, in light and dark.

Depends on bead 4. Lines: about +110 −95 product Rust, +50 −40 tests, +25 −20 docs.

**6. footplate: the moved rows drawn as bands.**

Only if question 4 is answered A.

Goal: the pages of Agents & you, Connection, Telemetry and Start at login are drawn as docs/look.md's "What every screen shares" has it. Their things stand as bands, their help lines go in tooltips except the Shell cards sentence, which stays on its row because it is the consent text, the page heads carry pills only where there is something to count, and a key hint bar stands only where a page has keys.

Where to look: `piece_band`, `band_shell` and `Piece` in `src/window/agents.rs`, docs/look.md, the footplate-screen skill, the Agent groups page as the model, and the sketches here for the state before.

Done when: each page passes the squint test against the Agent groups page, shown in shots from before and after side by side at equal size in light and dark, with each difference named. No word of a name, state or control changes, and the help lines are in tooltips. `.yardr/test` passes.

Depends on bead 5. Size large, and it can split by page. Lines: about +420 −300 product Rust, +200 −150 tests, +30 −30 docs.

**7. footplate-android: the Shell cards row in the yard sheet.**

Goal: the row, with its label, its sentence, its switch and the phone's gate, stands in the yard sheet under Rename this yard and Forget this yard, for the selected yard when the device is its operator's. `SettingsScreen` holds the phone's own choices only.

Where to look: footplate-android-a72a's plan (note 39519) and its diff. `ui/InboxScreen.kt` for the sheet, `ui/SettingsScreen.kt`, `model/SettingsModel.kt`, `MainActivity.kt` for the gate's prompt, and `YardSwitchShotsTest` and `SettingsShotsTest`. footplate's `src/window/shellcards.rs` for the words.

Done when: the row is in the sheet and not in `SettingsScreen`. A member's yard shows no row. Turning it on with a failed gate sends nothing, with a passed gate sends once with `weighed`, and turning it off sends at once, as a72a's tests say. The old-yard sentence shows. A shot of the row off and on stands in the sheet. `sh .yardr/test` passes.

Depends on a72a's wire, model and gate landing, or replaces its screen step if question 3 is answered B. Lines: about +55 −45 product Kotlin, +60 −60 tests, +6 −6 docs (AGENTS.md).

footplate-ios needs no bead. footplate-ios-m49h already puts the row where the rule wants it.
