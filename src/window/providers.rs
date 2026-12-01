//! The rail's Providers item and the view it opens: the open yard's harness
//! kinds as the yard's `Providers` call answers them, read only. The item is
//! a word at the rail's foot with one mark, a dot where something needs the
//! person. The view is built as the modes are: a list column of two entries
//! and the chosen entry's sheet beside it, in the settings' place. "Providers"
//! is what is available: what needs the person first, then one block for
//! each provider that a group or crew member burns, each kind that reaches it
//! with the models its agent lists, and one line for the kinds not in use.
//! "Assignments" is what is assigned: one table, a row for each group and
//! crew member that runs a harness kind, with the provider it burns, the
//! harness and the model. The rows are plain functions of the read, tested
//! with no screen; the model decides what needs the person
//! ([`Model::providers_needing`]) and when the yard is asked.

use gpui::{
    Context, Div, Focusable, FontWeight, Rgba, Stateful, Window, div, prelude::*, px, rems,
};

use super::Footplate;
use super::chrome::row_shell;
use super::metrics::{RAIL_DOT, RAIL_LABEL, RAIL_TILE, ROW_LAMP};
use super::rail::RailTip;
use super::ui::{keys_hint, small_button};
use crate::api::{ProviderKind, ProviderUse, Providers};
use crate::model::Model;
use crate::select;
use crate::theme::{Palette, TYPE_BODY, TYPE_CODE, TYPE_LABEL, TYPE_META, TYPE_SECTION};

/// What a group's or a crew member's model says where it names none: the
/// harness's own default applies.
const DEFAULT_MODEL: &str = "harness default";

/// The one quiet line while the yard is asked, over what was read or alone.
const ASKING: &str = "asking the yard";

/// What the Provider column says of a use that names no provider.
const NO_PROVIDER: &str = "\u{2014}";

/// The assignments' columns, in rems: fixed, so that the cells of every row
/// stand under the head's. The model takes what is left of the table, which
/// is [`TABLE_MIN`] at the least: in a pane narrower than that, as the
/// window's floor leaves beside the list, the table scrolls sideways and no
/// column is crushed.
const NAME_WIDTH: f32 = 8.;
const IS_WIDTH: f32 = 2.5;
const PROVIDER_WIDTH: f32 = 5.;
const HARNESS_WIDTH: f32 = 5.5;
const TABLE_MIN: f32 = 31.;

/// The view's two entries: what is available and what is assigned. Which one
/// shows is the window's, kept while it runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ProvidersEntry {
    /// What is available: what needs the person, each provider a group or
    /// crew member burns with the kinds that reach it, and the kinds not in
    /// use.
    #[default]
    Providers,
    /// What is assigned: the groups and crew members that run a harness
    /// kind, each with its provider, harness and model.
    Assignments,
}

impl ProvidersEntry {
    /// The entries in the order the list has them.
    pub const ALL: [ProvidersEntry; 2] = [ProvidersEntry::Providers, ProvidersEntry::Assignments];

    /// The entry's name, as its row and its sheet's head say it.
    pub fn name(self) -> &'static str {
        match self {
            ProvidersEntry::Providers => "Providers",
            ProvidersEntry::Assignments => "Assignments",
        }
    }

    /// The entry a step goes to: with two, the other, whichever way it goes
    /// round the ends.
    pub fn other(self) -> ProvidersEntry {
        match self {
            ProvidersEntry::Providers => ProvidersEntry::Assignments,
            ProvidersEntry::Assignments => ProvidersEntry::Providers,
        }
    }
}

/// What the item says under the pointer: its name, and how many kinds need
/// the person where any do; where the yard is away, that, as the modes'
/// tiles say it.
pub(crate) fn tip(live: bool, needing: usize) -> String {
    match (live, needing) {
        (false, _) => "the yard is away".to_string(),
        (true, 0) => "Providers".to_string(),
        (true, 1) => "Providers: 1 needs you".to_string(),
        (true, n) => format!("Providers: {n} need you"),
    }
}

/// Whether the pane's quiet line says the yard is asked: while a read is
/// out, and before any read where no notice says why there are no rows.
pub(crate) fn asking(out: bool, read: bool, notice: bool) -> bool {
    out || (!read && !notice)
}

/// Whether the item carries its dot: a kind needs the person and the yard
/// can be asked. What was read of a yard that is away says nothing of it.
/// The view's "Providers" entry carries the same dot, for the same reason.
pub(crate) fn marked(live: bool, needing: usize) -> bool {
    live && needing > 0
}

/// A kind's name for people: the harness's label, its kind where the yard
/// sent none.
pub(crate) fn label(kind: &ProviderKind) -> &str {
    match kind.label.is_empty() {
        true => &kind.kind,
        false => &kind.label,
    }
}

/// A provider word as people read it: the maker the yard's table gives it
/// (`Anthropic` for `claude`), and the word as it comes where the table has
/// none. The one place a provider word is turned into words.
pub(crate) fn provider_label<'a>(providers: &'a Providers, word: &'a str) -> &'a str {
    providers
        .providers
        .iter()
        .find(|known| known.name == word && !known.label.is_empty())
        .map_or(word, |known| &known.label)
}

/// What a block is of. A word is the provider as the yard's uses name it, so
/// two words of one maker are two blocks; what a use names no word of falls
/// where it fell before the yard named any: with the harness's maker, or
/// alone where it has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Key<'a> {
    /// A provider word a group or crew member burns (`claude`).
    Word(&'a str),
    /// The maker of the harness (`Anthropic`).
    Maker(&'a str),
    /// A harness with no maker of its own, standing alone: its kind.
    Kind(&'a str),
}

/// One provider's block: the kinds that reach it and are in use, in the
/// yard's order. A kind stands in the block of each provider its groups and
/// crew members burn, so a harness that reaches several stands in several.
pub(crate) struct Block<'a> {
    key: Key<'a>,
    head: &'a str,
    pub kinds: Vec<&'a ProviderKind>,
}

impl<'a> Block<'a> {
    /// The block's head: the provider by its maker where the yard names one
    /// for the word, the word as it comes where not, and for a harness with
    /// no maker of its own, its label.
    pub fn head(&self) -> &'a str {
        self.head
    }

    /// Whether the head already names the kind, so that a line of the
    /// kind's own label under it would say the same word twice.
    pub fn names(&self, kind: &ProviderKind) -> bool {
        self.head == label(kind)
    }
}

/// The blocks a kind in use stands in, each with its head: one for each
/// provider its groups and crew members burn, in the order they come, and
/// the block it stood in before the yard named providers where a use of it
/// names none, or where no use is there to say.
fn stands_in<'a>(providers: &'a Providers, kind: &'a ProviderKind) -> Vec<(Key<'a>, &'a str)> {
    let mut words: Vec<&str> = Vec::new();
    let mut bare = false;
    for used in kind.groups.iter().chain(&kind.crew) {
        match used.provider.as_str() {
            "" => bare = true,
            word if !words.contains(&word) => words.push(word),
            _ => {}
        }
    }
    let mut stands: Vec<(Key, &str)> = words
        .into_iter()
        .map(|word| (Key::Word(word), provider_label(providers, word)))
        .collect();
    if bare || stands.is_empty() {
        stands.push(match kind.provider.is_empty() {
            false => (Key::Maker(&kind.provider), &kind.provider),
            true => (Key::Kind(&kind.kind), label(kind)),
        });
    }
    stands
}

/// The blocks of one read: a block for each provider that a kind in use
/// reaches, in the order its first such kind comes. A kind that reaches two
/// providers stands in both.
pub(crate) fn blocks(providers: &Providers) -> Vec<Block<'_>> {
    let mut blocks: Vec<Block> = Vec::new();
    for kind in providers.kinds.iter().filter(|kind| kind.in_use) {
        for (key, head) in stands_in(providers, kind) {
            match blocks.iter_mut().find(|block| block.key == key) {
                Some(block) => block.kinds.push(kind),
                None => blocks.push(Block {
                    key,
                    head,
                    kinds: vec![kind],
                }),
            }
        }
    }
    blocks
}

/// The kinds the yard does not run, in its order.
pub(crate) fn idle(providers: &Providers) -> Vec<&ProviderKind> {
    providers.kinds.iter().filter(|kind| !kind.in_use).collect()
}

/// One group or crew member that runs a kind: a row of the assignments.
pub(crate) struct Use<'a> {
    pub kind: &'a ProviderKind,
    pub name: &'a str,
    /// What it is: `group` or `crew`.
    pub is: &'static str,
    /// The provider it burns, as the yard names it (`claude`): the use's
    /// own, not the kind's, since a harness may reach several. Empty where
    /// the yard names none.
    pub provider: &'a str,
    /// Empty where the harness's own default applies.
    pub model: &'a str,
}

impl<'a> Use<'a> {
    fn of(kind: &'a ProviderKind, used: &'a ProviderUse, is: &'static str) -> Use<'a> {
        Use {
            kind,
            name: &used.name,
            is,
            provider: &used.provider,
            model: &used.model,
        }
    }

    /// The model as the row says it.
    pub fn model_words(&self) -> &str {
        match self.model.is_empty() {
            true => DEFAULT_MODEL,
            false => self.model,
        }
    }

    /// The provider as the row says it: by its maker where the yard's table
    /// has one for the word, and none where the use names none. Never the
    /// kind's maker, which is who provides the harness, not what a use of
    /// it burns.
    pub fn provider_words(&self, providers: &'a Providers) -> Option<&'a str> {
        (!self.provider.is_empty()).then(|| provider_label(providers, self.provider))
    }
}

/// The assignments of one read: every group, the kinds in the yard's order
/// and each kind's groups in theirs, then every crew member the same way.
pub(crate) fn assignments(providers: &Providers) -> Vec<Use<'_>> {
    let groups = providers
        .kinds
        .iter()
        .flat_map(|kind| kind.groups.iter().map(|used| Use::of(kind, used, "group")));
    let crew = providers
        .kinds
        .iter()
        .flat_map(|kind| kind.crew.iter().map(|used| Use::of(kind, used, "crew")));
    groups.chain(crew).collect()
}

/// The one line of a kind in use under its label: the models its agent
/// lists, or why it lists none, in the yard's words.
pub(crate) fn models_line(kind: &ProviderKind) -> String {
    match (kind.models_unknown.is_empty(), kind.models.is_empty()) {
        (false, _) => format!("Models: not listed ({})", kind.models_unknown),
        (true, true) => "Models: none listed".to_string(),
        (true, false) => format!("Models: {}", kind.models.join(", ")),
    }
}

/// The quiet line under the blocks: the kinds not in use, by label.
pub(crate) fn idle_line(kinds: &[&ProviderKind]) -> String {
    let labels: Vec<&str> = kinds.iter().map(|kind| label(kind)).collect();
    format!("Not in use: {}", labels.join(", "))
}

/// A quiet line, as the view says what it has no rows for: small and in the
/// faint colour, with no red.
fn quiet(selector: &'static str, words: String, palette: Palette) -> Div {
    div()
        .debug_selector(move || selector.to_string())
        .text_size(rems(TYPE_META))
        .text_color(palette.faint)
        .child(words)
}

impl Footplate {
    /// Whether the Providers view stands where the conversation is: it was
    /// opened, and the yard answers and offers it. It is one live yard's: a
    /// yard that is away shows none (and it is shut when another is shown),
    /// and neither does a window that is not the operator's.
    pub(crate) fn providers_shown(&self) -> bool {
        self.providers_open
            && self.down.is_none()
            && self.model.as_ref().is_some_and(Model::providers_offered)
    }

    /// Shows the Providers view where the conversation is, or what was open
    /// again, as a press on its item does. Opening it asks the yard, which
    /// shows what it last read meanwhile; one sheet stands at a time, so the
    /// settings shut. While it shows the window holds the keys, and esc
    /// goes back.
    pub(crate) fn toggle_providers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.shut_menu();
        let opening = !self.providers_shown();
        if opening
            && (self.down.is_some() || !self.model.as_ref().is_some_and(Model::providers_offered))
        {
            return;
        }
        self.providers_open = opening;
        // One sheet stands at a time.
        self.settings_open = false;
        self.sheet_changed(cx);
        if opening {
            self.change(cx, Model::ask_providers);
        }
        let conversation = self.model.as_ref().and_then(|m| m.selected_conversation());
        let focus = match conversation {
            Some(_) if !self.sheet_open() => self.line.focus_handle(cx),
            _ => self.focus.clone(),
        };
        window.focus(&focus);
        cx.notify();
    }

    /// The rail's Providers, above Feedback or the gear, where the yard
    /// serves the call to an operator's window: its word alone, in the
    /// size of the labels under the other tiles, as Feedback's is, and
    /// for the same reason: a tile with a glyph would not leave the foot
    /// room at the window's least height. Its one mark is a small dot in
    /// the accent at the tile's top right, where a kind needs the person;
    /// else the word is as quiet as the gear's. It stands dimmed and inert
    /// while the yard is away, as the modes do, and with no dot: what it
    /// last read says nothing of a yard that cannot be asked.
    pub(crate) fn providers_tile(
        &self,
        needing: usize,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let live = self.down.is_none();
        let words = tip(live, needing);
        let color = match live {
            true => palette.faint,
            false => palette.disabled,
        };
        div()
            .id("providers")
            .debug_selector(|| "providers tile".to_string())
            .w(px(RAIL_TILE))
            .rounded_md()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .py_1()
            .mt_1()
            .when(self.providers_shown(), |el| el.bg(palette.open))
            .when(live, |el| {
                el.cursor_pointer()
                    .hover(|style| style.bg(palette.hover))
                    .on_click(cx.listener(|this, _, window, cx| this.toggle_providers(window, cx)))
            })
            .tooltip(move |_, cx| cx.new(|_| RailTip(words.clone())).into())
            .child(
                div()
                    .debug_selector(|| "providers tile label".to_string())
                    .flex_none()
                    .text_size(px(RAIL_LABEL))
                    .text_color(color)
                    .child("Providers"),
            )
            // The mark: the mode badges' accent, with no count. It stands
            // clear of the word's last letter, in the tile's corner.
            .children(marked(live, needing).then(|| {
                div()
                    .debug_selector(|| "providers tile dot".to_string())
                    .absolute()
                    .top(px(2.))
                    .right(px(2.))
                    .size(px(RAIL_DOT))
                    .rounded_full()
                    .bg(palette.accent)
            }))
    }

    /// The view's list: its two entries in the list column's rows, the
    /// chosen one filled as the open row of a mode's list is, a press on
    /// one showing it. "Providers" carries the rail item's dot at its right
    /// end where a kind needs the person; "Assignments" has none.
    ///
    /// The rows stand in a scroll of their own and not in the modes' list
    /// body: that one tracks the handle which keeps where the modes' lists
    /// stood, and a list of two rows would take that to the top, so the
    /// list of the mode under the view would stand there when it is shut.
    pub(crate) fn providers_list(
        &self,
        model: &Model,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let live = self.down.is_none();
        let dot = marked(live, model.providers_needing().len());
        let entries = ProvidersEntry::ALL.map(|entry| {
            let id = format!("providers entry {}", entry.name().to_lowercase());
            row_shell(id, self.providers_entry == entry, palette)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.providers_entry = entry;
                    cx.notify();
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(rems(TYPE_LABEL))
                        .child(entry.name()),
                )
                .when(entry == ProvidersEntry::Providers && dot, |el| {
                    el.child(
                        div()
                            .debug_selector(|| "providers entry dot".to_string())
                            .flex_none()
                            .size(px(RAIL_DOT))
                            .rounded_full()
                            .bg(palette.accent),
                    )
                })
        });
        div()
            .id("providers rows")
            .debug_selector(|| "providers rows".to_string())
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .py_1()
            .children(entries)
    }

    /// The chosen entry's sheet, beside the list column: the head with its
    /// way back and the entry's name, then what the yard last read of its
    /// providers as the entry shows it, as one column that scrolls. It
    /// starts at the window's top as a mode's pane does, its head in the
    /// title bar's strip: the column beside it has the band that keeps the
    /// traffic lights clear.
    pub(crate) fn talk_providers(
        &self,
        model: &Model,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let head = div()
            .p_3()
            .border_b_1()
            .border_color(palette.line)
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .debug_selector(|| "providers head".to_string())
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.providers_entry.name()),
            )
            .child(
                small_button("back (esc)".to_string(), palette)
                    .id("providers back")
                    .debug_selector(|| "providers back".to_string())
                    .flex_none()
                    .on_click(cx.listener(|this, _, window, cx| this.toggle_providers(window, cx))),
            );
        // Each entry's body has an id of its own, so that a scroll in one is
        // not carried to the other.
        let mut body = div()
            .id(("providers pane", self.providers_entry as usize))
            .debug_selector(|| "providers pane".to_string())
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_y_scroll()
            .p_4()
            .flex()
            .flex_col()
            .gap_4();
        // The quiet line, over what was read or alone before any read; and
        // a read that failed says so over what it left, in the Line
        // window's way: plain words, no red.
        let providers = model.providers();
        if asking(
            model.providers_asking(),
            providers.is_some(),
            model.providers_notice().is_some(),
        ) {
            body = body.child(quiet("providers asking", ASKING.to_string(), palette));
        }
        if let Some(notice) = model.providers_notice() {
            body = body.child(quiet("providers notice", notice.to_string(), palette));
        }
        if let Some(providers) = providers {
            body = match self.providers_entry {
                ProvidersEntry::Providers => {
                    self.providers_available(body, model, providers, palette)
                }
                ProvidersEntry::Assignments => {
                    self.providers_assigned(body, providers, palette, cx)
                }
            };
        }
        // The foot, as the settings' has it: the way back, and the
        // cheatsheet's door.
        let foot = div()
            .px_4()
            .py_2()
            .border_t_1()
            .border_color(palette.line)
            .flex()
            .flex_row()
            .items_baseline()
            .gap_1()
            .text_sm()
            .text_color(palette.faint)
            .child("esc goes back")
            .child("·")
            .child(keys_hint("keys hint providers", palette, cx));
        div()
            .debug_selector(|| "providers sheet".to_string())
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .justify_center()
            .bg(palette.side)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .max_w(rems(56.))
                    .flex()
                    .flex_col()
                    .bg(palette.ground)
                    .border_l_1()
                    .border_r_1()
                    .border_color(palette.line)
                    .child(head)
                    .child(body)
                    .child(foot),
            )
    }

    /// The "Providers" entry's rows from one read: what needs the person
    /// where any does, a block for each provider that a kind in use
    /// reaches, and the kinds not in use on a line.
    fn providers_available(
        &self,
        body: Stateful<Div>,
        model: &Model,
        providers: &Providers,
        palette: Palette,
    ) -> Stateful<Div> {
        let section = |words: &str, color: Rgba| {
            div()
                .text_size(rems(TYPE_SECTION))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color)
                .child(words.to_string())
        };
        // The sections in the order they stand, each parted from the one
        // above by a hairline, as a window's sections are.
        let mut sections = Vec::new();
        let needing = model.providers_needing();
        if !needing.is_empty() {
            let mut rows = div()
                .debug_selector(|| "providers needs".to_string())
                .flex()
                .flex_col()
                .gap_2()
                .child(section("Needs you", palette.text_accent));
            for kind in needing {
                let name = kind.kind.clone();
                rows = rows.child(
                    div()
                        .debug_selector(move || format!("providers needs {name}"))
                        .flex()
                        .items_start()
                        .gap_2()
                        .child(
                            div()
                                .flex_none()
                                .mt(px(5.))
                                .size(px(ROW_LAMP))
                                .rounded_full()
                                .bg(palette.accent),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .text_size(rems(TYPE_LABEL))
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(label(kind).to_string()),
                                )
                                .child(
                                    div()
                                        .text_size(rems(TYPE_META))
                                        .text_color(palette.text_accent)
                                        .child(kind.models_unknown.clone()),
                                ),
                        ),
                );
            }
            sections.push(rows);
        }
        for block in blocks(providers) {
            let head = block.head().to_string();
            let mut column = div()
                .debug_selector({
                    let head = head.clone();
                    move || format!("providers block {head}")
                })
                .flex()
                .flex_col()
                .gap_2()
                .child(section(&head, palette.text));
            for kind in &block.kinds {
                let mut one = div()
                    .debug_selector({
                        let name = kind.kind.clone();
                        move || format!("providers kind {name}")
                    })
                    .flex()
                    .flex_col()
                    .gap_1();
                if !block.names(kind) {
                    one = one.child(
                        div()
                            .text_size(rems(TYPE_LABEL))
                            .font_weight(FontWeight::MEDIUM)
                            .child(label(kind).to_string()),
                    );
                }
                let line = models_line(kind);
                one = one.child(
                    div()
                        .debug_selector({
                            let name = kind.kind.clone();
                            move || format!("providers models {name}")
                        })
                        .pl_3()
                        .text_size(rems(TYPE_META))
                        .text_color(palette.faint)
                        .child(line),
                );
                column = column.child(one);
            }
            sections.push(column);
        }
        let idle = idle(providers);
        if !idle.is_empty() {
            sections.push(quiet("providers idle", idle_line(&idle), palette));
        }
        if providers.kinds.is_empty() {
            sections.push(quiet(
                "providers none",
                "The yard names no harness kinds".to_string(),
                palette,
            ));
        }
        body.children(sections.into_iter().enumerate().map(|(n, section)| {
            section.when(n > 0, |el| {
                el.pt_4().border_t_1().border_color(palette.line)
            })
        }))
    }

    /// The "Assignments" entry's table from one read: a row for each group,
    /// then for each crew member, that runs a harness kind, under a head of
    /// the columns' names. Where none does, one quiet line.
    fn providers_assigned(
        &self,
        body: Stateful<Div>,
        providers: &Providers,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let rows = assignments(providers);
        if rows.is_empty() {
            return body.child(quiet(
                "providers assignments none",
                "No group or crew member runs a harness kind".to_string(),
                palette,
            ));
        }
        // A cell of a fixed width, so that the columns line up down the
        // rows and under the head's words.
        let cell = |width: f32| div().flex_none().w(rems(width));
        let head = div()
            .debug_selector(|| "providers assignments head".to_string())
            .flex()
            .items_baseline()
            .gap_2()
            .text_size(rems(TYPE_META))
            .text_color(palette.faint)
            .child(cell(NAME_WIDTH).child("Name"))
            .child(cell(IS_WIDTH).child("Is"))
            .child(cell(PROVIDER_WIDTH).child("Provider"))
            .child(cell(HARNESS_WIDTH).child("Harness"))
            .child(div().flex_1().min_w_0().child("Model"));
        let mono = select::mono(cx);
        let mut table = div()
            .debug_selector(|| "providers assignments".to_string())
            .flex()
            .flex_col()
            .gap_1()
            .child(head);
        for used in rows {
            let selector = format!("providers assignment {} {}", used.kind.kind, used.name);
            let model_selector = format!("{selector} model");
            let default = used.model.is_empty();
            let mut model_words = div()
                .debug_selector(move || model_selector.clone())
                .text_color(palette.faint)
                .child(used.model_words().to_string());
            // A model is typed as the yard's config has it: the code role.
            // The harness's default is words, in the meta.
            model_words = match (default, &mono) {
                (true, _) => model_words.text_size(rems(TYPE_META)),
                (false, Some(mono)) => model_words
                    .text_size(rems(TYPE_CODE))
                    .font_family(mono.clone()),
                (false, None) => model_words.text_size(rems(TYPE_CODE)),
            };
            // The provider as its maker, or a dash where the use names none.
            let provider = match used.provider_words(providers) {
                Some(words) => cell(PROVIDER_WIDTH)
                    .text_size(rems(TYPE_BODY))
                    .child(words.to_string()),
                None => cell(PROVIDER_WIDTH)
                    .text_size(rems(TYPE_BODY))
                    .text_color(palette.faint)
                    .child(NO_PROVIDER),
            };
            table = table.child(
                div()
                    .debug_selector(move || selector.clone())
                    .flex()
                    .items_baseline()
                    .gap_2()
                    .child(
                        cell(NAME_WIDTH)
                            .text_size(rems(TYPE_BODY))
                            .child(used.name.to_string()),
                    )
                    .child(
                        cell(IS_WIDTH)
                            .text_size(rems(TYPE_META))
                            .text_color(palette.faint)
                            .child(used.is),
                    )
                    .child(provider)
                    .child(
                        cell(HARNESS_WIDTH)
                            .text_size(rems(TYPE_BODY))
                            .child(label(used.kind).to_string()),
                    )
                    .child(model_words.flex_1().min_w_0()),
            );
        }
        body.child(
            div()
                .id("providers table")
                .flex()
                .flex_none()
                .overflow_x_scroll()
                .child(table.flex_1().min_w(rems(TABLE_MIN))),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::ProviderName;

    fn kind(kind: &str, label: &str, provider: &str, in_use: bool) -> ProviderKind {
        ProviderKind {
            kind: kind.into(),
            label: label.into(),
            provider: provider.into(),
            in_use,
            ..Default::default()
        }
    }

    fn used(name: &str, model: &str, provider: &str) -> ProviderUse {
        ProviderUse {
            name: name.into(),
            model: model.into(),
            provider: provider.into(),
        }
    }

    fn maker(name: &str, label: &str) -> ProviderName {
        ProviderName {
            name: name.into(),
            label: label.into(),
        }
    }

    /// The item's words under the pointer: its name alone, or how many
    /// need the person, or that the yard is away; and its dot, which a yard
    /// that is away has none of, whatever was read of it.
    #[test]
    fn the_item_says_how_many_kinds_need_the_person_and_marks_it_for_a_live_yard_only() {
        assert_eq!(tip(true, 0), "Providers");
        assert_eq!(tip(true, 1), "Providers: 1 needs you");
        assert_eq!(tip(true, 2), "Providers: 2 need you");
        assert_eq!(tip(false, 2), "the yard is away");
        assert!(!marked(true, 0));
        assert!(marked(true, 1));
        assert!(!marked(false, 1));
    }

    /// The pane's quiet line: while a read is out, over what was read or
    /// alone before any read; not after a read has answered, nor where a
    /// failed one has its words to say instead.
    #[test]
    fn the_pane_says_it_is_asking_while_a_read_is_out_and_before_any_read() {
        assert!(asking(true, true, false), "a read out over the last read");
        assert!(asking(true, false, false), "the first read, alone");
        assert!(asking(false, false, false), "none read and none out");
        assert!(!asking(false, true, false), "read and settled");
        assert!(!asking(false, false, true), "a failure's words instead");
        assert!(!asking(false, true, true), "a failure over the last read");
    }

    /// The view's two entries: "Providers" first, the one that is shown
    /// before any is chosen, and a step from either goes to the other.
    #[test]
    fn the_view_has_two_entries_and_a_step_goes_to_the_other() {
        assert_eq!(ProvidersEntry::default(), ProvidersEntry::Providers);
        let names: Vec<&str> = ProvidersEntry::ALL.iter().map(|e| e.name()).collect();
        assert_eq!(names, ["Providers", "Assignments"]);
        assert_eq!(
            ProvidersEntry::Providers.other(),
            ProvidersEntry::Assignments
        );
        assert_eq!(
            ProvidersEntry::Assignments.other(),
            ProvidersEntry::Providers
        );
    }

    /// A provider word is shown by the maker the yard's table gives it, and
    /// as it comes where the table has none for it, or has it with no label,
    /// as a yard from before the table has none at all.
    #[test]
    fn a_provider_word_is_shown_by_its_maker_and_as_it_comes_where_the_yard_names_none() {
        let providers = Providers {
            providers: vec![maker("claude", "Anthropic"), maker("kimi", "")],
            ..Default::default()
        };
        assert_eq!(provider_label(&providers, "claude"), "Anthropic");
        assert_eq!(provider_label(&providers, "codex"), "codex");
        assert_eq!(provider_label(&providers, "kimi"), "kimi");
        assert_eq!(provider_label(&Providers::default(), "claude"), "claude");
    }

    /// A block for each provider with a kind in use, in the order its first
    /// such kind comes, the kinds under it in the yard's order; a kind not
    /// in use is in none, and a harness with no provider is its own block
    /// under its label, which its line does not say twice.
    #[test]
    fn the_blocks_are_the_providers_that_have_a_kind_in_use() {
        let providers = Providers {
            kinds: vec![
                kind("claude", "Claude Code", "Anthropic", true),
                kind("codex", "Codex", "OpenAI", false),
                kind("opencode", "opencode", "", true),
                kind("pi", "pi", "", true),
                // Another harness of a provider that has one in use: it
                // joins that block, though it comes after the others.
                kind("claude-two", "Claude Two", "Anthropic", true),
                kind("grok", "Grok", "xAI", false),
            ],
            ..Default::default()
        };
        let blocks = blocks(&providers);
        let heads: Vec<&str> = blocks.iter().map(Block::head).collect();
        assert_eq!(heads, ["Anthropic", "opencode", "pi"]);
        let anthropic: Vec<&str> = blocks[0].kinds.iter().map(|k| k.kind.as_str()).collect();
        assert_eq!(anthropic, ["claude", "claude-two"]);
        assert!(!blocks[0].names(blocks[0].kinds[0]));
        assert!(blocks[1].names(blocks[1].kinds[0]));
        let idle = idle(&providers);
        assert_eq!(
            idle.iter().map(|k| k.kind.as_str()).collect::<Vec<_>>(),
            ["codex", "grok"]
        );
        assert_eq!(idle_line(&idle), "Not in use: Codex, Grok");
    }

    /// A harness may reach several providers, so a kind stands in the block
    /// of each provider its groups and crew members burn, each block headed
    /// by the provider's maker where the yard names one and by the word as it
    /// comes where not: two words of one maker are two blocks with one head.
    /// A use that names no provider leaves its kind in the block it stood in
    /// before the yard named any, and from a yard that names none every use
    /// is such a use, so the blocks are those of a yard with no uses at all.
    #[test]
    fn a_kind_stands_in_the_block_of_each_provider_its_uses_burn() {
        let mut claude = kind("claude", "Claude Code", "Anthropic", true);
        claude.groups = vec![
            used("builders", "opus", "claude"),
            used("labs", "", "claude-work"),
        ];
        claude.crew = vec![used("yardmaster", "", "claude")];
        let mut codex = kind("codex", "Codex", "OpenAI", true);
        codex.groups = vec![used("workers", "", "codex")];
        // opencode brings others' models: two providers, and a use that
        // names none, which leaves it a block of its own under its label.
        let mut opencode = kind("opencode", "opencode", "", true);
        opencode.groups = vec![
            used("a", "", "codex"),
            used("b", "", "claude"),
            used("c", "", ""),
        ];
        opencode.crew = vec![used("d", "", "codex")];
        // A word the yard has no maker for stands as it comes.
        let mut pi = kind("pi", "pi", "", true);
        pi.groups = vec![used("e", "", "kimi")];
        let mut providers = Providers {
            kinds: vec![
                claude,
                codex,
                opencode,
                pi,
                kind("grok", "Grok", "xAI", false),
            ],
            providers: vec![
                maker("claude", "Anthropic"),
                maker("claude-work", "Anthropic"),
                maker("codex", "OpenAI"),
            ],
        };
        let shown: Vec<(&str, Vec<&str>)> = blocks(&providers)
            .iter()
            .map(|block| {
                (
                    block.head(),
                    block.kinds.iter().map(|kind| kind.kind.as_str()).collect(),
                )
            })
            .collect();
        assert_eq!(
            shown,
            [
                ("Anthropic", vec!["claude", "opencode"]),
                ("Anthropic", vec!["claude"]),
                ("OpenAI", vec!["codex", "opencode"]),
                ("opencode", vec!["opencode"]),
                ("kimi", vec!["pi"]),
            ]
        );
        // A kind keeps its label line under a head that does not name it,
        // in each block it stands in, and not under the one that does.
        let all = blocks(&providers);
        assert!(!all[0].names(all[0].kinds[1]));
        assert!(all[3].names(all[3].kinds[0]));

        // From a yard that names no provider, every use is bare: each kind
        // stands once, under its maker or its label.
        for kind in &mut providers.kinds {
            for used in kind.groups.iter_mut().chain(kind.crew.iter_mut()) {
                used.provider.clear();
            }
        }
        providers.providers.clear();
        let heads: Vec<&str> = blocks(&providers).iter().map(Block::head).collect();
        assert_eq!(heads, ["Anthropic", "OpenAI", "opencode", "pi"]);
    }

    /// The assignments are every group, the kinds in the yard's order and
    /// each kind's groups in theirs, then every crew member the same way,
    /// each with the provider it burns by its maker (none where it burns
    /// none the yard names, and never the kind's maker) and the model it
    /// asks for, the harness's default where it names none; and a kind in
    /// use says what its agent lists, or why it lists none.
    #[test]
    fn the_assignments_are_every_group_then_every_crew_member_and_a_kind_says_what_its_agent_lists()
    {
        let mut claude = kind("claude", "Claude Code", "Anthropic", true);
        claude.groups = vec![
            used("builders", "opus", "claude"),
            used("keepers", "", "claude"),
        ];
        claude.crew = vec![used("yardmaster", "sonnet", "claude")];
        claude.models = vec!["fable".into(), "opus".into(), "sonnet".into()];
        // A kind with a maker whose use names no provider: the maker is who
        // provides the harness, not what the use burns.
        let mut codex = kind("codex", "Codex", "OpenAI", true);
        codex.groups = vec![used("workers", "", "")];
        let mut opencode = kind("opencode", "opencode", "", true);
        opencode.groups = vec![used("sonnet-reviewers", "anthropic/sonnet", "claude")];
        opencode.crew = vec![used("signalman", "", "")];
        let providers = Providers {
            kinds: vec![
                claude.clone(),
                codex,
                kind("grok", "Grok", "xAI", false),
                opencode,
            ],
            providers: vec![maker("claude", "Anthropic")],
        };
        let listed = assignments(&providers);
        let rows: Vec<(&str, &str, &str, &str, Option<&str>)> = listed
            .iter()
            .map(|row| {
                (
                    row.kind.kind.as_str(),
                    row.name,
                    row.is,
                    row.model_words(),
                    row.provider_words(&providers),
                )
            })
            .collect();
        assert_eq!(
            rows,
            [
                ("claude", "builders", "group", "opus", Some("Anthropic")),
                (
                    "claude",
                    "keepers",
                    "group",
                    "harness default",
                    Some("Anthropic")
                ),
                ("codex", "workers", "group", "harness default", None),
                (
                    "opencode",
                    "sonnet-reviewers",
                    "group",
                    "anthropic/sonnet",
                    Some("Anthropic")
                ),
                ("claude", "yardmaster", "crew", "sonnet", Some("Anthropic")),
                ("opencode", "signalman", "crew", "harness default", None),
            ]
        );
        // A yard that runs nothing has no row.
        assert!(assignments(&Providers::default()).is_empty());
        // The word as it comes where the yard's table has no maker for it.
        let bare = Providers {
            kinds: providers.kinds.clone(),
            ..Default::default()
        };
        assert_eq!(assignments(&bare)[0].provider_words(&bare), Some("claude"));

        assert_eq!(models_line(&claude), "Models: fable, opus, sonnet");
        // The agent could not list them: the yard's words, whole.
        claude.models.clear();
        claude.models_unknown = "claude: not signed in".into();
        assert_eq!(
            models_line(&claude),
            "Models: not listed (claude: not signed in)"
        );
        // Listed, and none: said as that.
        claude.models_unknown.clear();
        assert_eq!(models_line(&claude), "Models: none listed");
        // A yard that sent no label is named by the kind.
        assert_eq!(label(&kind("codex", "", "OpenAI", true)), "codex");
    }
}
