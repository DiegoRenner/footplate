//! The rail's Providers item and its pane: the open yard's harness kinds as
//! the yard's `Providers` call answers them, read only. The item is a word
//! at the rail's foot with one mark, a dot where something needs the person;
//! the pane is a sheet in the settings' place, with what needs the person
//! first, then one block for each provider that has a kind in use, each kind
//! with the groups and crew members that run it and the models its agent
//! lists, and one line for the kinds not in use. The rows are plain functions
//! of the read, tested with no screen; the model decides what needs the
//! person ([`Model::providers_needing`]) and when the yard is asked.

use gpui::{AnyElement, Context, Focusable, FontWeight, Rgba, Window, div, prelude::*, px, rems};

use super::Footplate;
use super::metrics::{RAIL_DOT, RAIL_LABEL, RAIL_TILE, ROW_LAMP};
use super::rail::RailTip;
use super::ui::{band, keys_hint, small_button};
use crate::api::{ProviderKind, Providers};
use crate::model::Model;
use crate::select;
use crate::theme::{Palette, TYPE_BODY, TYPE_CODE, TYPE_LABEL, TYPE_META, TYPE_SECTION};

/// What a group's or a crew member's model says where it names none: the
/// harness's own default applies.
const DEFAULT_MODEL: &str = "harness default";

/// The one quiet line while the yard is asked, over what was read or alone.
const ASKING: &str = "asking the yard";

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

/// One provider's block: the kinds of it that are in use, in the yard's
/// order. A harness with no provider of its own, one that brings others'
/// models, stands in a block of its own under its label.
pub(crate) struct Block<'a> {
    pub kinds: Vec<&'a ProviderKind>,
}

impl<'a> Block<'a> {
    /// The block's head: the provider, or the label of the one kind that
    /// has none.
    pub fn head(&self) -> &'a str {
        let first = self.kinds[0];
        match first.provider.is_empty() {
            true => label(first),
            false => &first.provider,
        }
    }

    /// Whether `kind` stands in this block: the same provider, and for a
    /// kind with none, itself.
    fn takes(&self, kind: &ProviderKind) -> bool {
        let first = self.kinds[0];
        first.provider == kind.provider && (!kind.provider.is_empty() || first.kind == kind.kind)
    }

    /// Whether the head already names the kind, so that a line of the
    /// kind's own label under it would say the same word twice.
    pub fn names(&self, kind: &ProviderKind) -> bool {
        self.head() == label(kind)
    }
}

/// The blocks of one read: a block for each provider with a kind in use,
/// in the order its first such kind comes.
pub(crate) fn blocks(providers: &Providers) -> Vec<Block<'_>> {
    let mut blocks: Vec<Block> = Vec::new();
    for kind in providers.kinds.iter().filter(|kind| kind.in_use) {
        match blocks.iter_mut().find(|block| block.takes(kind)) {
            Some(block) => block.kinds.push(kind),
            None => blocks.push(Block { kinds: vec![kind] }),
        }
    }
    blocks
}

/// The kinds the yard does not run, in its order.
pub(crate) fn idle(providers: &Providers) -> Vec<&ProviderKind> {
    providers.kinds.iter().filter(|kind| !kind.in_use).collect()
}

/// One group or crew member on a kind, with the model it asks for.
pub(crate) struct Use<'a> {
    pub name: &'a str,
    /// What it is: `group` or `crew`.
    pub is: &'static str,
    /// Empty where the harness's own default applies.
    pub model: &'a str,
}

impl Use<'_> {
    /// The model as the row says it.
    pub fn model_words(&self) -> &str {
        match self.model.is_empty() {
            true => DEFAULT_MODEL,
            false => self.model,
        }
    }
}

/// The groups of a kind, then its crew members, in the yard's order.
pub(crate) fn uses(kind: &ProviderKind) -> Vec<Use<'_>> {
    let groups = kind.groups.iter().map(|used| Use {
        name: &used.name,
        is: "group",
        model: &used.model,
    });
    let crew = kind.crew.iter().map(|used| Use {
        name: &used.name,
        is: "crew",
        model: &used.model,
    });
    groups.chain(crew).collect()
}

/// The one line of a kind in use under its rows: the models its agent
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

impl Footplate {
    /// Whether the Providers pane stands where the conversation is: it was
    /// opened, and the yard answers and offers it. It is one live yard's: a
    /// yard that is away shows none (and it is shut when another is shown),
    /// and neither does a window that is not the operator's.
    pub(crate) fn providers_shown(&self) -> bool {
        self.providers_open
            && self.down.is_none()
            && self.model.as_ref().is_some_and(Model::providers_offered)
    }

    /// Shows the Providers pane where the conversation is, or what was open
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

    /// The pane over the settings' place: the head with its way back, then
    /// what the yard last read of its providers, as one column that
    /// scrolls. Where the content reaches up into the title bar (`top`
    /// pixels) it starts under an empty band, as the settings' sheet does.
    pub(crate) fn talk_providers(
        &self,
        model: &Model,
        palette: Palette,
        top: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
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
                    .child("Providers"),
            )
            .child(
                small_button("back (esc)".to_string(), palette)
                    .id("providers back")
                    .debug_selector(|| "providers back".to_string())
                    .flex_none()
                    .on_click(cx.listener(|this, _, window, cx| this.toggle_providers(window, cx))),
            );
        let mut body = div()
            .id("providers pane")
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
        let quiet = |selector: &'static str, words: String| {
            div()
                .debug_selector(move || selector.to_string())
                .text_size(rems(TYPE_META))
                .text_color(palette.faint)
                .child(words)
        };
        let providers = model.providers();
        if asking(
            model.providers_asking(),
            providers.is_some(),
            model.providers_notice().is_some(),
        ) {
            body = body.child(quiet("providers asking", ASKING.to_string()));
        }
        if let Some(notice) = model.providers_notice() {
            body = body.child(quiet("providers notice", notice.to_string()));
        }
        if let Some(providers) = providers {
            body = self.providers_rows(body, model, providers, palette, cx);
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
        let sheet = div()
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
            );
        match top > 0. {
            false => sheet.into_any_element(),
            true => div()
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .flex_col()
                .bg(palette.side)
                .child(band(top, palette).debug_selector(|| "providers band".to_string()))
                .child(sheet.min_h_0())
                .into_any_element(),
        }
    }

    /// The pane's rows from one read: what needs the person where any
    /// does, a block for each provider with a kind in use, and the kinds
    /// not in use on a line.
    fn providers_rows(
        &self,
        body: gpui::Stateful<gpui::Div>,
        model: &Model,
        providers: &Providers,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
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
        let mono = select::mono(cx);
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
                for used in uses(kind) {
                    let selector = format!("providers use {} {}", kind.kind, used.name);
                    let model_selector = format!("{selector} model");
                    let default = used.model.is_empty();
                    let mut model_words = div()
                        .debug_selector(move || model_selector.clone())
                        .text_color(palette.faint)
                        .child(used.model_words().to_string());
                    // A model is typed as the yard's config has it: the code
                    // role. The harness's default is words, in the meta.
                    model_words = match (default, &mono) {
                        (true, _) => model_words.text_size(rems(TYPE_META)),
                        (false, Some(mono)) => model_words
                            .text_size(rems(TYPE_CODE))
                            .font_family(mono.clone()),
                        (false, None) => model_words.text_size(rems(TYPE_CODE)),
                    };
                    // The name, what it is and the model in columns, so that
                    // the models line up down a kind's rows.
                    one = one.child(
                        div()
                            .debug_selector(move || selector.clone())
                            .flex()
                            .items_baseline()
                            .gap_3()
                            .pl_3()
                            .child(
                                div()
                                    .flex_none()
                                    .min_w(rems(10.))
                                    .text_size(rems(TYPE_BODY))
                                    .child(used.name.to_string()),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .w(rems(3.))
                                    .text_size(rems(TYPE_META))
                                    .text_color(palette.faint)
                                    .child(used.is),
                            )
                            .child(model_words.flex_1().min_w_0()),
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
            sections.push(
                div()
                    .debug_selector(|| "providers idle".to_string())
                    .text_size(rems(TYPE_META))
                    .text_color(palette.faint)
                    .child(idle_line(&idle)),
            );
        }
        if providers.kinds.is_empty() {
            sections.push(
                div()
                    .debug_selector(|| "providers none".to_string())
                    .text_size(rems(TYPE_META))
                    .text_color(palette.faint)
                    .child("The yard names no harness kinds"),
            );
        }
        body.children(sections.into_iter().enumerate().map(|(n, section)| {
            section.when(n > 0, |el| {
                el.pt_4().border_t_1().border_color(palette.line)
            })
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::ProviderUse;

    fn kind(kind: &str, label: &str, provider: &str, in_use: bool) -> ProviderKind {
        ProviderKind {
            kind: kind.into(),
            label: label.into(),
            provider: provider.into(),
            in_use,
            ..Default::default()
        }
    }

    fn used(name: &str, model: &str) -> ProviderUse {
        ProviderUse {
            name: name.into(),
            model: model.into(),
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

    /// A kind's rows are its groups then its crew, a model left out is the
    /// harness's default, and its line is the models listed or why none.
    #[test]
    fn a_kind_lists_its_groups_and_crew_with_their_models_and_what_its_agent_lists() {
        let mut claude = kind("claude", "Claude Code", "Anthropic", true);
        claude.groups = vec![used("builders", "opus"), used("keepers", "")];
        claude.crew = vec![used("yardmaster", "sonnet")];
        claude.models = vec!["fable".into(), "opus".into(), "sonnet".into()];
        let listed = uses(&claude);
        let rows: Vec<(&str, &str, &str)> = listed
            .iter()
            .map(|row| (row.name, row.is, row.model_words()))
            .collect();
        assert_eq!(
            rows,
            [
                ("builders", "group", "opus"),
                ("keepers", "group", "harness default"),
                ("yardmaster", "crew", "sonnet"),
            ]
        );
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
