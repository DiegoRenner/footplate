//! The rail's Providers item and the view it opens: the open yard's harness
//! kinds as the yard's `Providers` call answers them, and what its store says
//! of its providers as `ProviderStatus` does, read only. The item is a word at
//! the rail's foot with one mark, a dot where something needs the person. The
//! view is built as the modes are: a list column of two entries and the chosen
//! entry's pane beside it, to the window's right edge, as Decide's panes
//! stand beside its list. "Providers" is what is
//! available: what needs the person first (a sign-in lost, a usage window used
//! up, a group paused, a kind whose agent lists no models), then one block for
//! each provider that a group or crew member burns, with its plan and usage
//! windows under its head and each kind that reaches it with the models its
//! agent lists, and one line for the kinds not in use. "Assignments" is what
//! is assigned: a table of the groups, then one of the crew members, that run
//! a harness kind, with the provider each burns, the harness and the model. The
//! rows are plain functions of the reads, tested with no screen; the model
//! decides what needs the person ([`Model::providers_needing`]) and when the
//! yard is asked.

use std::fmt::Display;

use chrono::{DateTime, TimeZone, Utc};
use gpui::{
    AnyElement, Context, Div, Focusable, FontWeight, Rgba, SharedString, Stateful, Window, div,
    prelude::*, px, relative, rems,
};

use super::Footplate;
use super::chrome::row_shell;
use super::metrics::{RADIUS_CARD, RAIL_DOT, RAIL_LABEL, RAIL_TILE, ROW_LAMP, ledger_fits};
use super::rail::RailTip;
use super::ui::{link_word, quiet_button, shorten, small_button};
use crate::api::{
    LimitWindow, ProviderKind, ProviderLimits, ProviderStatus, ProviderUse, Providers,
};
use crate::model::{self, FlowView, Model, Need, ProviderStep, StepCard};
use crate::select;
use crate::theme::{Palette, TYPE_BODY, TYPE_CODE, TYPE_LABEL, TYPE_META, TYPE_TITLE, mix};

/// What a group's or a crew member's model says where it names none: the
/// harness's own default applies.
const DEFAULT_MODEL: &str = "harness default";

/// The one quiet line while the yard is asked, over what was read or alone.
const ASKING: &str = "asking the yard";

/// What a provider's block says where the source could not read its usage:
/// the source's own words stand behind the pointer.
const USAGE_NOT_READ: &str = "usage not read";

/// What the Provider column says of a use that names no provider.
const NO_PROVIDER: &str = "\u{2014}";

/// What a provider's usage says where the yard has its answers and none
/// tells of a window: the source read it, and the provider knows of no limit.
const NO_LIMITS: &str = "no limits known";

/// The one quiet line over the providers card: what the pane is, and how
/// to read a window's bar.
const EXPLAIN: &str = "Who provides the agents of this yard, as it last answered. Windows show how far each is spent, the tick where the yard would have it by now.";

/// What a row signed in that no stage uses says, before its link to Build.
const UNSTAGED: &str = "no stage uses it yet";

/// The link that opens Build, where a group is made and a stage routed.
const BUILD_LINK: &str = "Build \u{2192}";

/// What stands for a step whose card is open: a press opens it.
const IN_DECIDE: &str = "in Decide \u{2192}";

/// What a row's harness says where it is not on the yard's machine and the
/// yard has the file to install it from.
const INSTALLS_HERE: &str = "the yard can install it on this machine";

/// The divider over the rows of the kinds the yard can bring in.
const NOT_IN_USE: &str = "Not in use";

/// The height of a row's step button, in pixels: a ledger row's line and a
/// little, not a card's.
const STEP_BUTTON: f32 = 26.;

/// The "…" that opens a row's menu, in pixels: the design's control height,
/// as wide as it is high. In the table it stands at the right end of the
/// harness's cell, and every row keeps the room for it, whether it has a step
/// to offer or not, so that the cell wraps its words alike in each.
const MENU_BUTTON: f32 = 32.;

/// The height of an item of a row's menu, in pixels: the design's target, as
/// the picture menu's item has it.
const MENU_ITEM: f32 = 32.;

/// The least width of a row's open menu, in rems: `Remove sign-in`, or
/// `Remove Codex sign-in` where the kind is named, at the label size.
const MENU_WIDTH: f32 = 11.;

/// What the state cell of a paused group's row says: the person set its
/// limit to 0, so it claims no bead.
const PAUSED_STATE: &str = "paused \u{b7} limit 0";

/// The assignments' columns, in rems: fixed, so that the cells of every row
/// stand under the head's. The model takes what is left of the table, which
/// is [`TABLE_MIN`] at the least: in a pane narrower than that, as the
/// window's floor leaves beside the list, the table scrolls sideways and no
/// column is crushed. The name's holds a group's name of [`NAME_CHARS`] at
/// the body size (`yardr-design-visual-designers`, 29), at about 7.5 pixels
/// a char as DejaVu Sans draws them, the widest face the window meets.
/// The name's cell holds the row's lamp before the name, too. The state's
/// is the last, where a paused group says so (`paused · limit 0` at the
/// meta size).
pub(crate) const NAME_WIDTH: f32 = 15.;
pub(crate) const PROVIDER_WIDTH: f32 = 5.;
pub(crate) const HARNESS_WIDTH: f32 = 5.5;
const STATE_WIDTH: f32 = 6.5;
const TABLE_MIN: f32 = 42.5;

/// How many chars of a name its cell shows before an ellipsis
/// (`ui::shorten`): the cell never wraps, and the whole name is in its
/// tooltip.
const NAME_CHARS: usize = 29;

/// The providers table's two fixed columns, in rems: the provider's (its
/// name and plan, and the cause under them, which wraps) and the harness's
/// (a chip with its counts, and the models under it, which wrap). The usage
/// column between them takes the rest, the same in every row.
/// [`LEDGER_LEAST`](super::metrics::LEDGER_LEAST) is the pane that holds them.
pub(crate) const LEDGER_PROVIDER: f32 = 11.5;
pub(crate) const LEDGER_HARNESS: f32 = 9.5;

/// A usage window's line, in rems: its label (`monthly premium`), the bar
/// (at most [`WINDOW_BAR_WIDTH`], at least [`WINDOW_BAR_MIN`], the same in
/// every row since the usage column is), the percent (`used up` at the
/// most) and the reset (`18 Dec 00:00`), each at the right of its own. The
/// table's label has room for `monthly premium`. In the narrow pane's stack
/// the label and the percent are a little narrower and there is no reset;
/// its label still shows enough of a shared prefix to tell windows apart.
/// Every line of the table has these widths, so its bars and numbers stand
/// in columns across the providers.
pub(crate) const WINDOW_LABEL_WIDTH: f32 = 8.;
pub(crate) const WINDOW_BAR_WIDTH: f32 = 7.5;
pub(crate) const WINDOW_BAR_MIN: f32 = 2.;
pub(crate) const WINDOW_PERCENT_WIDTH: f32 = 3.25;
pub(crate) const WINDOW_RESET_WIDTH: f32 = 5.5;
const WINDOW_LABEL_NARROW: f32 = 6.;
const WINDOW_PERCENT_NARROW: f32 = 3.375;

/// How many chars of a window's label its cell shows before an ellipsis, in
/// the table and in the narrow pane's stack. The latter leaves enough of
/// `monthly premium`, `monthly chat` and `monthly code` to tell them apart.
const WINDOW_LABEL_CHARS: usize = 16;
const WINDOW_LABEL_NARROW_CHARS: usize = 12;

/// The bar's height in pixels: a quiet measure, thinner than a line. The
/// target's tick stands 3 pixels over it at each end.
const WINDOW_BAR_HEIGHT: f32 = 4.;

/// The pane's head, in pixels: as high as the list column's head beside it.
const PANE_HEAD: f32 = 44.;

/// The head's pills and a harness's chip, in pixels.
const PILL_HEIGHT: f32 = 22.;
const CHIP_HEIGHT: f32 = 20.;

/// The gap between a row's lamp and its text, in pixels.
const LAMP_GAP: f32 = 9.;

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

    /// The entry's name, as its row and its pane's head say it.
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

    /// What names the block among the others, which the head does not: two
    /// words of one maker are two blocks under one head.
    fn id(&self) -> String {
        match self.key {
            Key::Word(word) => format!("word {word}"),
            Key::Maker(maker) => format!("maker {maker}"),
            Key::Kind(kind) => format!("kind {kind}"),
        }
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

/// The kinds the yard does not run and cannot bring in, in its order: the
/// ones a row of their own under "Not in use" leaves to the quiet line.
pub(crate) fn idle(providers: &Providers) -> Vec<&ProviderKind> {
    providers
        .kinds
        .iter()
        .filter(|kind| !kind.in_use && !offered(kind))
        .collect()
}

/// Whether a kind not in use has a row of its own under "Not in use": the
/// yard can bring it in today, since it is installed or has a file to fetch,
/// and it has a way to sign in. A yard from before it said sends neither,
/// and none has.
pub(crate) fn offered(kind: &ProviderKind) -> bool {
    !kind.in_use && (kind.installed.unwrap_or(false) || kind.fetch) && !kind.ways.is_empty()
}

/// The kinds that have a row of their own under "Not in use", in the yard's
/// order.
pub(crate) fn not_in_use(providers: &Providers) -> Vec<&ProviderKind> {
    providers
        .kinds
        .iter()
        .filter(|kind| offered(kind))
        .collect()
}

/// How a kind signs in, in a row's words: by a subscription (a way of its
/// own login), by a key (the yard's `API key`), or by either. Nothing where
/// it names no way.
pub(crate) fn ways_words(ways: &[String]) -> &'static str {
    let key = |way: &String| way.to_lowercase().ends_with("key");
    match (ways.iter().any(|way| !key(way)), ways.iter().any(key)) {
        (true, true) => "subscription or key",
        (true, false) => "subscription",
        (false, true) => "key",
        (false, false) => "",
    }
}

/// What a row says of a kind's way to being used: its three lamps, the next
/// step it offers, the steps its menu offers, and whether no stage uses it
/// though it is signed in.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RowState {
    pub installed: bool,
    pub signed_in: bool,
    pub in_use: bool,
    /// The one step the row offers, where it offers any.
    pub next: Option<Next>,
    /// The steps of the row's menu, in the order they stand: what the kind
    /// can take now, which is none until the yard has said what is paused.
    pub menu: Vec<Next>,
    /// Signed in, and no group of it is named by a route: no stage's bead
    /// reaches it, which Build changes.
    pub unstaged: bool,
}

/// A row's next step, and the open card that stands for it already, by bead
/// and ask, where one does: the row then says "in Decide" and opens it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Next {
    pub step: ProviderStep,
    pub card: Option<(String, u64)>,
}

/// The state of a kind's row, from what the yard said of the kind, what needs
/// the person, the groups the status says are paused, and the open cards that
/// stand for a step. The next step is the first that applies: signing in
/// again where the kind's sign-in was lost, installing where it is not
/// installed and the yard has a file for it, signing in where it is
/// installed, has a way and is not signed in, and none otherwise; a yard from
/// before it said offers none. The menu's steps are [`menu_steps`]'s.
pub(crate) fn row_state(
    kind: &ProviderKind,
    needing: &[Need],
    status: Option<&ProviderStatus>,
    cards: &[StepCard],
) -> RowState {
    let signed_out = needing
        .iter()
        .any(|need| matches!(need, Need::SignedOut { kind: out, .. } if *out == kind.kind));
    let installed = kind.installed.unwrap_or(false);
    let signed_in = !kind.signed_in.is_empty();
    // `SignedOut` predates these fields. Keep an old yard's cause visible,
    // but do not offer a write it cannot serve.
    let step = if kind.installed.is_none() {
        None
    } else if signed_out {
        Some(ProviderStep::SignInAgain)
    } else if !installed && kind.fetch {
        Some(ProviderStep::Install)
    } else if installed && !kind.ways.is_empty() && !signed_in {
        Some(ProviderStep::SignIn)
    } else {
        None
    };
    // The same gate for the menu: a yard from before the fields serves none
    // of these steps, and what is paused is the status's to say.
    let menu = match (kind.installed, status) {
        (Some(_), Some(status)) => menu_steps(kind, status),
        _ => Vec::new(),
    };
    RowState {
        installed,
        signed_in,
        in_use: kind.in_use,
        next: step.map(|step| next(&kind.kind, step, cards)),
        menu: menu
            .into_iter()
            .map(|step| next(&kind.kind, step, cards))
            .collect(),
        unstaged: signed_in && !kind.groups.iter().any(|group| group.routed),
    }
}

/// The steps a kind's menu offers, in the order they stand, from the groups
/// of it the status says are paused: Turn off while a group of it works, Turn
/// on once every one is paused, and with it Remove sign-in where the kind is
/// signed in. A kind no group runs is off too, as the yard counts it, so it
/// offers Remove sign-in alone; it has nothing to turn on or off. A crew
/// member that runs the kind does not hold either back: the yard refuses
/// Turn off and Remove sign-in in one line that says which member to move,
/// and the row shows it.
pub(crate) fn menu_steps(kind: &ProviderKind, status: &ProviderStatus) -> Vec<ProviderStep> {
    let paused = |group: &ProviderUse| {
        status
            .paused
            .iter()
            .any(|paused| paused.group == group.name && paused.kind == kind.kind)
    };
    let off = kind.groups.iter().all(paused);
    let mut steps = Vec::new();
    if !kind.groups.is_empty() {
        steps.push(match off {
            true => ProviderStep::On,
            false => ProviderStep::Off,
        });
    }
    if off && !kind.signed_in.is_empty() {
        steps.push(ProviderStep::Remove);
    }
    steps
}

/// A step of `kind` with the open card that stands for it, where one does.
pub(crate) fn next(kind: &str, step: ProviderStep, cards: &[StepCard]) -> Next {
    Next {
        step,
        card: cards
            .iter()
            .find(|card| card.kind == kind && card.step == step.word())
            .map(|card| (card.bead.clone(), card.ask)),
    }
}

/// Whether the items of `kind`'s steps in the row of `block` name it. A step
/// turns the whole kind off, wherever its groups burn, so a bare "Turn off"
/// says which only where the row holds the kind alone and no other row holds
/// it: a row of several kinds names each, and so does the row of a kind that
/// stands in the rows of several providers, as opencode and pi do.
pub(crate) fn names_kind(block: &Block<'_>, kind: &ProviderKind, blocks: &[Block<'_>]) -> bool {
    block.kinds.len() > 1
        || blocks
            .iter()
            .filter(|other| other.kinds.iter().any(|stands| stands.kind == kind.kind))
            .count()
            > 1
}

/// One group or crew member that runs a kind: a row of the assignments.
pub(crate) struct Use<'a> {
    pub kind: &'a ProviderKind,
    pub name: &'a str,
    /// The provider it burns, as the yard names it (`claude`): the use's
    /// own, not the kind's, since a harness may reach several. Empty where
    /// the yard names none.
    pub provider: &'a str,
    /// Empty where the harness's own default applies.
    pub model: &'a str,
}

impl<'a> Use<'a> {
    fn of(kind: &'a ProviderKind, used: &'a ProviderUse) -> Use<'a> {
        Use {
            kind,
            name: &used.name,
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

/// The assignments of one read, in two parts: every group, the kinds in the
/// yard's order and each kind's groups in theirs, then every crew member the
/// same way.
pub(crate) fn assignments(providers: &Providers) -> (Vec<Use<'_>>, Vec<Use<'_>>) {
    let groups = providers
        .kinds
        .iter()
        .flat_map(|kind| kind.groups.iter().map(|used| Use::of(kind, used)));
    let crew = providers
        .kinds
        .iter()
        .flat_map(|kind| kind.crew.iter().map(|used| Use::of(kind, used)));
    (groups.collect(), crew.collect())
}

/// The models a kind's agent lists, joined by a middle dot, which stand
/// behind the pointer on its chip, or why it lists none, in the yard's words,
/// which stand under the chip where the agent could not list. The bool says
/// which: true for the models, which are typed as the yard's config has them,
/// false for the words.
pub(crate) fn models_line(kind: &ProviderKind) -> (String, bool) {
    match (kind.models_unknown.is_empty(), kind.models.is_empty()) {
        (false, _) => (format!("not listed ({})", kind.models_unknown), false),
        (true, true) => ("none listed".to_string(), false),
        (true, false) => (kind.models.join(" \u{b7} "), true),
    }
}

/// The quiet line under the blocks: the kinds not in use, by label.
pub(crate) fn idle_line(kinds: &[&ProviderKind]) -> String {
    let labels: Vec<&str> = kinds.iter().map(|kind| label(kind)).collect();
    format!("Not in use: {}", labels.join(", "))
}

/// The `limits` rows of the yard's status that a block shows, each once, in
/// the yard's order: for a block of a provider word, the rows that name the
/// word, and for a block of a maker or of a harness alone, the rows of the
/// words its kinds map to. A kind maps to a word through the status's
/// `kinds`, which is the yard's own: the word of the source that says the
/// kind's limits, none where no source does. Two kinds that burn one word,
/// or map to it, show its row once. A group's own login is not told apart:
/// the yard maps by kind and provider word alone, so every row of the word
/// shows.
pub(crate) fn block_limits<'a>(
    block: &Block<'_>,
    status: &'a ProviderStatus,
) -> Vec<&'a ProviderLimits> {
    let words = block_words(block, Some(status));
    status
        .limits
        .iter()
        .filter(|row| words.contains(&row.provider.as_str()))
        .collect()
}

/// The provider words whose rows a block shows, as [`block_limits`] says:
/// its own word, or the words its kinds map to through the status's table,
/// none where there is no status to say.
fn block_words<'a>(block: &Block<'a>, status: Option<&'a ProviderStatus>) -> Vec<&'a str> {
    match block.key {
        Key::Word(word) => vec![word],
        Key::Maker(_) | Key::Kind(_) => block
            .kinds
            .iter()
            .filter_map(|kind| {
                status.and_then(|status| status.kinds.iter().find(|row| row.kind == kind.kind))
            })
            .map(|row| row.provider.as_str())
            .filter(|word| !word.is_empty())
            .collect(),
    }
}

/// Which of the things that need the person stand in which block's row, and
/// which in none: a lost sign-in and a kind that lists no models in each
/// block the kind stands in, a used-up window in each block that shows its
/// provider's rows. The first part has one list for each block, in the
/// blocks' order; the second is what no block shows (a kind not in use, or
/// not in the read of the providers at all, a provider no use burns), which
/// stands as a row of its own above the rest.
pub(crate) fn needs_by_block<'n, 'a>(
    blocks: &[Block<'_>],
    needing: &'n [Need<'a>],
    providers: &Providers,
    status: Option<&ProviderStatus>,
) -> (Vec<Vec<&'n Need<'a>>>, Vec<&'n Need<'a>>) {
    let mut by_block: Vec<Vec<&Need>> = blocks.iter().map(|_| Vec::new()).collect();
    let mut alone = Vec::new();
    for need in needing {
        let keys: Vec<Key> = match need {
            Need::SignedOut { kind, .. } => providers
                .kinds
                .iter()
                .find(|known| known.kind == *kind && known.in_use)
                .map(|known| {
                    stands_in(providers, known)
                        .into_iter()
                        .map(|(key, _)| key)
                        .collect()
                })
                .unwrap_or_default(),
            Need::ModelsUnknown(kind) => stands_in(providers, kind)
                .into_iter()
                .map(|(key, _)| key)
                .collect(),
            Need::UsedUp { provider, .. } => blocks
                .iter()
                .filter(|block| block_words(block, status).contains(provider))
                .map(|block| block.key)
                .collect(),
        };
        let mut placed = false;
        for (n, block) in blocks.iter().enumerate() {
            if keys.contains(&block.key) {
                by_block[n].push(need);
                placed = true;
            }
        }
        if !placed {
            alone.push(need);
        }
    }
    (by_block, alone)
}

/// What a row that needs the person says under its name: each cause's
/// words, joined by a middle dot.
pub(crate) fn cause_line<Tz: TimeZone>(
    needs: &[&Need],
    providers: &Providers,
    now: &DateTime<Tz>,
) -> String
where
    Tz::Offset: Display,
{
    needs
        .iter()
        .map(|need| need_words(need, providers, now))
        .collect::<Vec<_>>()
        .join(" \u{b7} ")
}

/// The name a row of its own is headed by, for a need that no block shows:
/// the kind's label (its word where the read of the providers has not got
/// it), or the provider by its maker.
pub(crate) fn need_head<'a>(need: &Need<'a>, providers: &'a Providers) -> &'a str {
    match need {
        Need::SignedOut { kind, .. } => providers
            .kinds
            .iter()
            .find(|known| known.kind == *kind)
            .map_or(*kind, label),
        Need::UsedUp { provider, .. } => provider_label(providers, provider),
        Need::ModelsUnknown(kind) => label(kind),
    }
}

/// Whether a need is about `kind`, so that its chip in the row takes the
/// accent: a lost sign-in or a kind that lists no models. A used-up window
/// is the provider's, not a harness's.
fn concerns(need: &Need, kind: &ProviderKind) -> bool {
    match need {
        Need::SignedOut { kind: out, .. } => *out == kind.kind,
        Need::ModelsUnknown(silent) => silent.kind == kind.kind,
        Need::UsedUp { .. } => false,
    }
}

/// How many of a kind's groups and crew members burn the provider of
/// `block`, as the chip's words beside it say: `6 groups, 3 crew`, `1 group`,
/// `1 crew`, nothing where none does. A block of a provider word counts the
/// uses that name it; one of a maker or of a harness alone counts the uses
/// that name no word, which is why the kind stands there.
pub(crate) fn uses_line(block: &Block<'_>, kind: &ProviderKind) -> String {
    let burns = |used: &&ProviderUse| match block.key {
        Key::Word(word) => used.provider == word,
        Key::Maker(_) | Key::Kind(_) => used.provider.is_empty(),
    };
    let groups = kind.groups.iter().filter(burns).count();
    let crew = kind.crew.iter().filter(burns).count();
    let mut parts = Vec::new();
    match groups {
        0 => {}
        1 => parts.push("1 group".to_string()),
        n => parts.push(format!("{n} groups")),
    }
    if crew > 0 {
        parts.push(format!("{crew} crew"));
    }
    parts.join(", ")
}

/// The words beside a kind's chip in the wide ledger: how many of its
/// groups and crew burn the provider, then how many models its agent lists,
/// by a middle dot. A kind whose models are not listed says why under the
/// chip instead, so the count is left out here.
pub(crate) fn chip_words(block: &Block<'_>, kind: &ProviderKind) -> String {
    let uses = uses_line(block, kind);
    if !kind.models_unknown.is_empty() {
        return uses;
    }
    let count = models_count(kind);
    match uses.is_empty() {
        true => count,
        false => format!("{uses} \u{b7} {count}"),
    }
}

/// How the usage column names a login the yard read a provider under: the
/// yard's `ambient` is the machine's own, an `env:` word a key a group was
/// given (the rest of the word is its hash, which says nothing to a person),
/// and any other word as it came.
pub(crate) fn login_words(login: &str) -> &str {
    match login {
        "ambient" => "this machine's login",
        login if login.starts_with("env:") => "a group's own login",
        login => login,
    }
}

/// Whether a row's answers, of which it has some, tell of no limit: none
/// failed and none has a window the usage column would draw. Its source
/// read the provider, and the provider knows of no limit.
pub(crate) fn no_limits_known<Tz: TimeZone>(limits: &[&ProviderLimits], now: &DateTime<Tz>) -> bool
where
    Tz::Offset: Display,
{
    !limits.is_empty()
        && limits.iter().all(|limits| {
            limits.unknown.is_empty()
                && limits.windows.iter().all(|window| {
                    let shown = window_row(window, now);
                    shown.label.is_empty() && shown.percent.is_none() && shown.reset.is_empty()
                })
        })
}

/// What a chip says in place of the models: how many the agent lists, or
/// that it lists none.
pub(crate) fn models_count(kind: &ProviderKind) -> String {
    match (kind.models_unknown.is_empty(), kind.models.len()) {
        (false, _) => "not listed".to_string(),
        (true, 0) => "none listed".to_string(),
        (true, 1) => "1 model".to_string(),
        (true, n) => format!("{n} models"),
    }
}

/// A kind's line in the usage column where no source of the yard says its
/// limits, so that its row has no windows: not a thing that needs the
/// person, and said in the yard's own terms of what is missing.
pub(crate) fn no_usage_line(kind: &ProviderKind) -> String {
    format!("no source of this yard reads {}'s limits", label(kind))
}

/// Whether the status says no source reads the limits of `kind`.
pub(crate) fn unread_by_sources(status: &ProviderStatus, kind: &ProviderKind) -> bool {
    status
        .kinds
        .iter()
        .any(|row| row.kind == kind.kind && !row.unknown.is_empty())
}

/// A time as the view says it, in the zone of `now`: the time of day alone
/// where it is today's, and after the day where it is not, in the words
/// Decide's history heads a day with (`Yesterday 09:30`, `4 Dec 01:27`).
/// Nothing for a time that cannot be read.
fn when<Tz: TimeZone>(at: &str, now: &DateTime<Tz>) -> String
where
    Tz::Offset: Display,
{
    let zone = now.timezone();
    match DateTime::parse_from_rfc3339(at) {
        Ok(time) => {
            let day = time.with_timezone(&zone).date_naive();
            let clock = model::clock_time(at, &zone);
            match day == now.date_naive() {
                true => clock,
                false => format!(
                    "{} {clock}",
                    model::decided_day(Some(day), now.date_naive())
                ),
            }
        }
        Err(_) => String::new(),
    }
}

/// How long ago a time was, in the window's short words: `now`, `5m ago`,
/// `2h ago`, `3d ago`. Nothing for a time that cannot be read.
fn ago<Tz: TimeZone>(at: &str, now: &DateTime<Tz>) -> String
where
    Tz::Offset: Display,
{
    match model::waits(at, now).as_str() {
        "" => String::new(),
        "now" => "now".to_string(),
        waited => format!("{waited} ago"),
    }
}

/// How far a window is used, as a whole percent: the provider's own where it
/// gives one, else what it has used of its limit. Never 100 for a window that
/// is not used up, which 99.6 is not.
fn used_percent(window: &LimitWindow) -> Option<u32> {
    let percent = window.used_percent.or(match (window.used, window.limit) {
        (Some(used), Some(limit)) if limit > 0. => Some(used / limit * 100.),
        _ => None,
    })?;
    let whole = percent.round().max(0.);
    Some(match percent < 100. {
        true => whole.min(99.) as u32,
        false => whole as u32,
    })
}

/// One usage window as its row says it, in five parts: the label (with the
/// model after it where the window counts for one alone), how far it is used
/// as a whole percent where the provider says, where the yard would have it
/// by now (the target's tick), whether it is used up, and the reset's words.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct WindowRow {
    pub label: String,
    pub percent: Option<u32>,
    /// The share of the window that has passed, as a whole percent up to
    /// 100, where the provider says.
    pub target: Option<u32>,
    pub used_up: bool,
    /// When it resets (`14:30`, `4 Dec 01:53`), or `until 14:30` while it
    /// is used up; empty where the provider names no reset.
    pub reset: String,
}

impl WindowRow {
    /// What stands after the bar: the percent, or `used up`.
    pub fn amount(&self) -> String {
        match (self.used_up, self.percent) {
            (true, _) => "used up".to_string(),
            (false, Some(percent)) => format!("{percent}%"),
            (false, None) => String::new(),
        }
    }

    /// Whether it is used further than the target, so that its fill and
    /// percent stand in the ink: not while used up, which says more.
    pub fn over(&self) -> bool {
        !self.used_up
            && matches!((self.percent, self.target), (Some(percent), Some(target)) if percent > target)
    }

    /// How much of the bar is filled, from 0 to 1: all of it while used
    /// up, none where there is no percent.
    pub fn filled(&self) -> f32 {
        match (self.used_up, self.percent) {
            (true, _) => 1.,
            (false, Some(percent)) => percent.min(100) as f32 / 100.,
            (false, None) => 0.,
        }
    }
}

/// A usage window's row. What the provider does not say is left out: a
/// window with no percent has no bar and says its reset alone, and one with
/// neither is its label.
pub(crate) fn window_row<Tz: TimeZone>(window: &LimitWindow, now: &DateTime<Tz>) -> WindowRow
where
    Tz::Offset: Display,
{
    let label = match window.model.is_empty() {
        true => window.label.clone(),
        false => format!("{} {}", window.label, window.model),
    };
    let reset = when(&window.resets_at, now);
    let used_up = model::window_used_up(window, &now.with_timezone(&Utc));
    let reset = match (used_up, reset.is_empty()) {
        (true, false) => format!("until {reset}"),
        _ => reset,
    };
    WindowRow {
        label: label.trim().to_string(),
        percent: used_percent(window),
        target: window
            .target_percent
            .map(|target| target.round().clamp(0., 100.) as u32),
        used_up,
        reset,
    }
}

/// The meta words at the right of a provider's head line: when the yard
/// last told of its windows. That is `at`, when the answer last changed, which for a provider
/// that stays quiet is long ago and is not when it was last read, so it says
/// "as of" and not "read".
pub(crate) fn as_of_line<Tz: TimeZone>(at: &str, now: &DateTime<Tz>) -> String
where
    Tz::Offset: Display,
{
    match ago(at, now).as_str() {
        "" => String::new(),
        told => format!("as of {told}"),
    }
}

/// What a cause says under the name of the row it stands in, which names
/// the provider already: a lost sign-in by the kind's label, how long ago
/// and whose session it was, a window used up by its label and until when,
/// and a kind that lists no models by its label (the yard's words for why
/// stand where its models would).
pub(crate) fn need_words<Tz: TimeZone>(
    need: &Need,
    providers: &Providers,
    now: &DateTime<Tz>,
) -> String
where
    Tz::Offset: Display,
{
    match need {
        Need::SignedOut { kind, at, who } => {
            let name = providers
                .kinds
                .iter()
                .find(|known| known.kind == *kind)
                .map_or(*kind, label);
            let mut words = format!("{name} sign-in lost");
            let ago = ago(at, now);
            if !ago.is_empty() {
                words = format!("{words} {ago}");
            }
            if !who.is_empty() {
                words = format!("{words} \u{b7} {who}");
            }
            words
        }
        Need::UsedUp {
            window,
            model,
            resets_at,
            ..
        } => {
            let window = [*window, *model]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            match when(resets_at, now).as_str() {
                "" => format!("{window} used up"),
                until => format!("{window} used up until {until}"),
            }
        }
        Need::ModelsUnknown(kind) => format!("{} lists no models", label(kind)),
    }
}

/// What names a cause that stands as a row of its own, for the debug
/// selectors of the tests: a kind that lists no models by its kind, and each
/// of the others by what it is about.
fn need_key(need: &Need) -> String {
    match need {
        Need::SignedOut { kind, .. } => format!("signed out {kind}"),
        Need::UsedUp {
            provider,
            window,
            model,
            ..
        } => match model.is_empty() {
            true => format!("used up {provider} {window}"),
            false => format!("used up {provider} {window} {model}"),
        },
        Need::ModelsUnknown(kind) => kind.kind.clone(),
    }
}

/// A line of small words in the faint colour, as the quiet lines of the
/// pane and the words under a provider's name are.
fn meta_line(words: String, palette: Palette) -> Div {
    div()
        .text_size(rems(TYPE_META))
        .text_color(palette.faint)
        .child(words)
}

/// A quiet line, as the view says what it has no rows for: small and in the
/// faint colour, with no red.
fn quiet(selector: &'static str, words: String, palette: Palette) -> Div {
    meta_line(words, palette).debug_selector(move || selector.to_string())
}

/// The ground of a row that needs the person: the accent at a tenth over the
/// card's raised ground, as Build's picked stage mixes the accent over the
/// window's. The palette has no token for it, and a mix needs no value of
/// its own in either look.
fn tint(palette: Palette) -> Rgba {
    mix(palette.accent, 0.10, palette.raised)
}

/// The edge of what is drawn in the accent's outline (the "need you" pill, a
/// chip of a kind that needs the person): the accent short of its full
/// strength over the raised ground, so that it is an edge and not a fill.
fn tint_edge(palette: Palette) -> Rgba {
    mix(palette.accent, 0.45, palette.raised)
}

/// A row's state lamp: green where nothing on the row needs the person, the
/// accent where something does, and hollow where it is paused, the person's
/// own doing.
fn lamp(state: Lamp, palette: Palette) -> Div {
    let dot = div().flex_none().size(px(ROW_LAMP)).rounded_full();
    match state {
        Lamp::Ok => dot.bg(palette.ok),
        Lamp::Needs => dot.bg(palette.accent),
        Lamp::Paused | Lamp::Off => dot.border_1().border_color(palette.disabled),
        Lamp::Next => dot.border_1().border_color(palette.accent),
    }
}

/// What a row's lamp says. A step's lamp is green where the step is done,
/// in the accent's outline where it is the row's next, and hollow otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lamp {
    Ok,
    Needs,
    Paused,
    Off,
    Next,
}

/// A pill of the pane's head: a count in a rounded outline, quiet; with the
/// green lamp before it for what is in use, or in the accent for what needs
/// the person.
fn pill(selector: &'static str, words: String, green: bool, needs: bool, palette: Palette) -> Div {
    div()
        .debug_selector(move || selector.to_string())
        .flex_none()
        .flex()
        .items_center()
        .gap(px(6.))
        .h(px(PILL_HEIGHT))
        .px(px(9.))
        .rounded_full()
        .border_1()
        .border_color(match needs {
            true => tint_edge(palette),
            false => palette.strong,
        })
        .text_size(rems(TYPE_META))
        .font_weight(FontWeight::MEDIUM)
        .text_color(match needs {
            true => palette.text_accent,
            false => palette.faint,
        })
        .whitespace_nowrap()
        .when(green, |el| {
            el.child(div().flex_none().size(px(7.)).rounded_full().bg(palette.ok))
        })
        .child(words)
}

/// A count of things as a pill says it: `1 group`, `2 groups`.
fn counted(n: usize, one: &str, many: &str) -> String {
    match n {
        1 => format!("1 {one}"),
        n => format!("{n} {many}"),
    }
}

/// A harness's chip: its label in a small rounded outline on the hover
/// ground, in the accent's outline where the row's need is about it.
fn chip(selector: String, words: String, needs: bool, palette: Palette) -> Div {
    div()
        .debug_selector(move || selector.clone())
        .flex_none()
        .flex()
        .items_center()
        .h(px(CHIP_HEIGHT))
        .px_2()
        .rounded_full()
        .bg(palette.hover)
        .border_1()
        .border_color(match needs {
            true => tint_edge(palette),
            false => palette.strong,
        })
        .text_size(rems(TYPE_META))
        .text_color(match needs {
            true => palette.text_accent,
            false => palette.text,
        })
        .whitespace_nowrap()
        .child(words)
}

/// A card of the pane: the raised ground in a hairline, its head a bold
/// name and a quiet subtitle after a middle dot, with what stands at the
/// head's right; the rows under it.
fn card(
    selector: String,
    name: &'static str,
    subtitle: &'static str,
    right: Option<Div>,
    palette: Palette,
) -> Div {
    let head = div()
        .debug_selector({
            let selector = format!("{selector} head");
            move || selector.clone()
        })
        .flex()
        .items_baseline()
        .gap(px(6.))
        .px_4()
        .py_3()
        .border_b_1()
        .border_color(palette.line)
        .whitespace_nowrap()
        .overflow_hidden()
        .child(
            div()
                .flex_none()
                .text_size(rems(TYPE_LABEL))
                .font_weight(FontWeight::SEMIBOLD)
                .child(name),
        )
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_size(rems(TYPE_BODY))
                .text_color(palette.faint)
                .child(format!("\u{b7} {subtitle}")),
        )
        .children(right.map(|right| div().flex_1().flex().justify_end().child(right)));
    div()
        .debug_selector(move || selector.clone())
        .flex_none()
        .flex()
        .flex_col()
        .bg(palette.raised)
        .border_1()
        .border_color(palette.line)
        .rounded(px(RADIUS_CARD))
        .overflow_hidden()
        .child(head)
}

/// One usage window as a line of the usage column: its label, a bar of how
/// far it is used with a tick where the yard would have it by now, the
/// percent at the right of its column, and the reset after it; where
/// `reset` is false (the narrow pane) the reset is left out. Each part has
/// a width of its own that every line of the table shares, so the bars and
/// the numbers stand in columns down the providers. The fill is quiet, in
/// the ink past the target, and full in the accent while the window is used
/// up; a window with no percent has an empty bar.
fn window_line(shown: &WindowRow, selector: String, reset: bool, palette: Palette) -> Div {
    let fill = match (shown.used_up, shown.over()) {
        (true, _) => palette.accent,
        (false, true) => palette.text,
        (false, false) => palette.disabled,
    };
    let strong = shown.used_up || shown.over();
    let words = match shown.used_up {
        true => palette.text_accent,
        false if shown.over() => palette.text,
        false => palette.faint,
    };
    let bar = {
        let bar_selector = format!("{selector} bar");
        let tick_selector = format!("{selector} tick");
        div()
            .debug_selector(move || bar_selector.clone())
            .relative()
            .flex_1()
            .min_w(rems(WINDOW_BAR_MIN))
            .max_w(rems(WINDOW_BAR_WIDTH))
            .h(px(WINDOW_BAR_HEIGHT))
            .rounded_full()
            .bg(palette.open)
            .child(
                div()
                    .h_full()
                    .rounded_full()
                    .bg(fill)
                    .w(relative(shown.filled())),
            )
            .children(shown.target.map(|target| {
                div()
                    .debug_selector(move || tick_selector.clone())
                    .absolute()
                    .top(px(-3.))
                    .h(px(WINDOW_BAR_HEIGHT + 6.))
                    .w(px(1.))
                    .left(relative(target as f32 / 100.))
                    .bg(palette.text)
            }))
    };
    let percent_selector = format!("{selector} percent");
    let reset_selector = format!("{selector} reset");
    let (label_width, percent_width) = match reset {
        true => (WINDOW_LABEL_WIDTH, WINDOW_PERCENT_WIDTH),
        false => (WINDOW_LABEL_NARROW, WINDOW_PERCENT_NARROW),
    };
    div()
        .debug_selector(move || selector.clone())
        .flex()
        .items_center()
        .gap_2()
        .text_size(rems(TYPE_META))
        .child(
            div()
                .flex_none()
                .w(rems(label_width))
                .whitespace_nowrap()
                .overflow_hidden()
                .child(shorten(
                    &shown.label,
                    match reset {
                        true => WINDOW_LABEL_CHARS,
                        false => WINDOW_LABEL_NARROW_CHARS,
                    },
                )),
        )
        .child(bar)
        .child(
            div()
                .debug_selector(move || percent_selector.clone())
                .flex_none()
                .w(rems(percent_width))
                .flex()
                .justify_end()
                .whitespace_nowrap()
                .text_color(words)
                .when(strong, |el| el.font_weight(FontWeight::MEDIUM))
                .child(shown.amount()),
        )
        .when(reset, |el| {
            el.child(
                // A reset on another day while used up (`until 2 Dec
                // 00:05`) is longer than the column: it wraps in it, at the
                // right, rather than run into the percent.
                div()
                    .debug_selector(move || reset_selector.clone())
                    .flex_none()
                    .w(rems(WINDOW_RESET_WIDTH))
                    .text_right()
                    .text_color(match shown.used_up {
                        true => palette.text_accent,
                        false => palette.faint,
                    })
                    .when(shown.used_up, |el| el.font_weight(FontWeight::MEDIUM))
                    .child(shown.reset.clone()),
            )
        })
}

/// The key at the right of the providers card's head: a bar with its tick,
/// and what the two say.
fn bar_key(palette: Palette) -> Div {
    div()
        .debug_selector(|| "providers key".to_string())
        .flex()
        .items_center()
        .gap(px(5.))
        .text_size(rems(TYPE_META))
        .text_color(palette.faint)
        .child(
            div()
                .relative()
                .flex_none()
                .w(px(22.))
                .h(px(WINDOW_BAR_HEIGHT))
                .rounded_full()
                .bg(palette.open)
                .child(
                    div()
                        .h_full()
                        .w(relative(0.55))
                        .rounded_full()
                        .bg(palette.disabled),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(-3.))
                        .h(px(WINDOW_BAR_HEIGHT + 6.))
                        .w(px(1.))
                        .left(relative(0.7))
                        .bg(palette.text),
                ),
        )
        .child("used \u{b7} target")
}

/// One provider's row of the ledger, as the providers card has it whether
/// the pane is wide or narrow: what it needs of the person, its answers from
/// the yard's status, and the kinds that reach it.
struct Ledger<'a> {
    /// The row's name: the provider's maker, or a harness alone.
    head: &'a str,
    /// The block it is, where it is one; none for a need that no block
    /// shows, which is a row of its own.
    block: Option<&'a Block<'a>>,
    needs: Vec<&'a Need<'a>>,
    limits: Vec<&'a ProviderLimits>,
    /// The kinds of the block that no source reads the limits of.
    unread: Vec<&'a ProviderKind>,
    /// What the row offers under its cause: a kind's "Sign in again", a
    /// kind no stage uses, and what the yard said to a step.
    extras: Vec<Extra>,
    /// The steps its kinds can take now, behind the "…" at its right edge;
    /// none where none can, and for a need that stands in no provider's row.
    menu: Option<Menu>,
}

/// A row's menu: the key the window keeps it open by, and its items.
struct Menu {
    key: String,
    items: Vec<MenuItem>,
}

/// One item of a row's menu: a step of one kind, and the words it stands
/// under.
struct MenuItem {
    kind: String,
    words: String,
    next: Next,
}

impl MenuItem {
    /// The item for `next`, a step of `kind`, which names the kind where it
    /// is `named`: a step turns the kind off, and a row holds several kinds
    /// or a kind stands in the rows of several providers, so a bare "Turn
    /// off" would not say which it turns off.
    fn of(kind: &ProviderKind, next: Next, named: bool) -> MenuItem {
        let words = match (named, next.step) {
            (false, step) => step.label().to_string(),
            (true, ProviderStep::Remove) => format!("Remove {} sign-in", label(kind)),
            (true, step) => format!("{} {}", step.label(), label(kind)),
        };
        MenuItem {
            kind: kind.kind.clone(),
            words,
            next,
        }
    }
}

impl Menu {
    /// The menu of a row from the items of the kinds it holds, or none where
    /// no kind has a step to take.
    fn of(key: String, items: Vec<MenuItem>) -> Option<Menu> {
        (!items.is_empty()).then_some(Menu { key, items })
    }
}

/// One thing a row of the providers offers or says under its name, for one
/// kind of it.
enum Extra {
    /// The kind's sign-in was lost: its "Sign in again", or the card that
    /// stands for it.
    Step {
        kind: String,
        label: String,
        next: Next,
    },
    /// The kind is signed in and no stage uses it: a line and a way to
    /// Build. `label` names it where the row has several kinds.
    Unstaged { kind: String, label: Option<String> },
    /// The yard refused the kind's last step, in its words.
    Refused { kind: String, line: String },
}

impl<'a> Ledger<'a> {
    /// The plan beside the name: the first answer's that names one.
    fn plan(&self) -> Option<&'a str> {
        self.limits
            .iter()
            .map(|row| row.plan.as_str())
            .find(|plan| !plan.is_empty())
    }

    /// The quiet line under the name where nothing needs the person: when
    /// the yard last told of the provider, and nothing where it has no
    /// answer: a kind that no source reads says so once, in the usage
    /// column.
    fn told<Tz: TimeZone>(&self, now: &DateTime<Tz>) -> String
    where
        Tz::Offset: Display,
    {
        self.limits
            .iter()
            .map(|row| as_of_line(&row.at, now))
            .find(|told| !told.is_empty())
            .unwrap_or_default()
    }
}

/// The ledger's provider cell: the lamp, the name with the plan after it in
/// quiet words, and under them the cause in the accent where the row needs
/// the person, else when the yard last told of it; the narrow pane's stack
/// has no room to spare for the last, and leaves it out.
fn provider_cell<Tz: TimeZone>(
    row: &Ledger<'_>,
    narrow: bool,
    providers: &Providers,
    now: &DateTime<Tz>,
    extras: Vec<AnyElement>,
    palette: Palette,
) -> Div
where
    Tz::Offset: Display,
{
    let head = row.head.to_string();
    let named = |what: &str| format!("providers {what} {head}");
    let under = match row.needs.is_empty() {
        true if narrow => None,
        true => {
            let told = row.told(now);
            (!told.is_empty()).then(|| {
                let selector = named("as of");
                meta_line(told, palette).debug_selector(move || selector.clone())
            })
        }
        false => {
            let selector = named("cause");
            Some(
                div()
                    .debug_selector(move || selector.clone())
                    .mt(px(1.))
                    .text_size(rems(TYPE_META))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(palette.text_accent)
                    .child(cause_line(&row.needs, providers, now)),
            )
        }
    };
    let state = match row.needs.is_empty() {
        true => Lamp::Ok,
        false => Lamp::Needs,
    };
    div()
        .flex()
        .items_start()
        .gap(px(LAMP_GAP))
        .min_w_0()
        // On the first line of the text beside it.
        .child(lamp(state, palette).mt(px(5.)).debug_selector({
            let selector = named("dot");
            move || selector.clone()
        }))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_baseline()
                        .gap_x(px(4.))
                        .child(
                            div()
                                .text_size(rems(TYPE_LABEL))
                                .font_weight(FontWeight::MEDIUM)
                                .child(head.clone()),
                        )
                        .children(row.plan().map(|plan| {
                            let selector = named("plan");
                            meta_line(plan.to_string(), palette)
                                .debug_selector(move || selector.clone())
                        })),
                )
                .children(under)
                .children(extras),
        )
}

/// The control of a step: its button, or, where its card is open, "in
/// Decide" as a link that opens the card. While a step is `out` every
/// button is inert, since the yard is asked one at a time.
fn step_control(
    kind: &str,
    next: &Next,
    words: String,
    out: bool,
    palette: Palette,
    cx: &mut Context<Footplate>,
) -> AnyElement {
    if let Some((bead, ask)) = next.card.clone() {
        return link_word(
            format!("providers in decide {kind}"),
            IN_DECIDE.into(),
            palette,
        )
        .on_click(cx.listener(move |this, _, _, cx| this.open_card(bead.clone(), ask, cx)))
        .into_any_element();
    }
    let step = next.step;
    let named = kind.to_string();
    let selector = format!("providers step {kind}");
    small_button(words, palette)
        .id(SharedString::from(selector.clone()))
        .debug_selector(move || selector.clone())
        .flex_none()
        .min_h(px(STEP_BUTTON))
        .py_0()
        .text_size(rems(TYPE_META))
        .when(out, |el| el.text_color(palette.disabled).cursor_default())
        .when(!out, |el| {
            el.on_click(cx.listener(move |this, _, _, cx| {
                this.change(cx, |m| m.provider_step(&named, step));
            }))
        })
        .into_any_element()
}

/// The "…" of a row, quiet, which opens its menu (or shuts it, `open`); none
/// where the row has no menu. `tip` is what it says under the pointer.
fn menu_button(
    menu: Option<&Menu>,
    open: bool,
    tip: String,
    palette: Palette,
    cx: &mut Context<Footplate>,
) -> Option<AnyElement> {
    let menu = menu?;
    let selector = format!("providers menu {}", menu.key);
    let key = menu.key.clone();
    quiet_button("\u{2026}".to_string(), palette)
        .id(SharedString::from(selector.clone()))
        .debug_selector(move || selector.clone())
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(px(MENU_BUTTON))
        .px_0()
        .text_size(rems(TYPE_LABEL))
        // The chip beside it is shorter than the button: lift it, so that
        // their centres meet.
        .mt(px(-3.))
        .when(open, |el| el.bg(palette.hover).text_color(palette.text))
        .tooltip(move |_, cx| cx.new(|_| RailTip(tip.clone())).into())
        .on_click(cx.listener(move |this, _, _, cx| this.toggle_providers_menu(&key, cx)))
        .into_any_element()
        .into()
}

/// A row's open menu, under its columns and at their right edge, in a box as
/// the yard card's menu is: one item for each step its kinds can take now.
fn menu_panel(menu: &Menu, out: bool, palette: Palette, cx: &mut Context<Footplate>) -> Div {
    let selector = format!("providers menu list {}", menu.key);
    div().flex().justify_end().child(
        div()
            .debug_selector(move || selector.clone())
            .min_w(rems(MENU_WIDTH))
            .flex()
            .flex_col()
            .gap_1()
            .p_1()
            .rounded_md()
            .border_1()
            .border_color(palette.line)
            .bg(palette.ground)
            .children(
                menu.items
                    .iter()
                    .map(|item| menu_item(item, out, palette, cx)),
            ),
    )
}

/// One item of a row's menu. A press shuts the menu and asks the yard for
/// the step's card, as a button of the row does; where that card stands open
/// already the item says `in Decide →` and a press opens it, with nothing
/// asked. While a step is `out` the item is inert, since the yard is asked
/// one at a time.
fn menu_item(
    item: &MenuItem,
    out: bool,
    palette: Palette,
    cx: &mut Context<Footplate>,
) -> Stateful<Div> {
    let selector = format!(
        "providers menu item {} {}",
        item.kind,
        item.next.step.word()
    );
    let row = div()
        .id(SharedString::from(selector.clone()))
        .debug_selector(move || selector.clone())
        .min_h(px(MENU_ITEM))
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .px_2()
        .rounded_md()
        .text_size(rems(TYPE_LABEL))
        .whitespace_nowrap()
        .child(item.words.clone());
    let kind = item.kind.clone();
    let step = item.next.step;
    match (item.next.card.clone(), out) {
        (Some((bead, ask)), _) => row
            .cursor_pointer()
            .hover(|style| style.bg(palette.hover))
            .child(
                div()
                    .text_size(rems(TYPE_META))
                    .text_color(palette.link)
                    .child(IN_DECIDE),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.providers_menu = None;
                this.open_card(bead.clone(), ask, cx)
            })),
        (None, true) => row.text_color(palette.disabled).cursor_default(),
        (None, false) => row
            .cursor_pointer()
            .hover(|style| style.bg(palette.hover))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.providers_menu = None;
                this.change(cx, |m| m.provider_step(&kind, step));
            })),
    }
}

/// The harness's column of a row in the table, as wide as the head's: its
/// cell, and at its right end the row's "…", which is the row's right edge,
/// or the room of its width where the row has none, so that the cell wraps
/// alike in every row. The button stands inside the column and not beside
/// it, since the table holds the width the window's 1200 pixels leave it and
/// has none to give.
fn harness_column(cell: Div, menu: Option<AnyElement>) -> Div {
    let room = || div().flex_none().size(px(MENU_BUTTON)).into_any_element();
    div()
        .flex_none()
        .w(rems(LEDGER_HARNESS))
        .flex()
        .items_start()
        .gap_1()
        .child(cell.flex_1().min_w_0())
        .child(menu.unwrap_or_else(room))
}

/// The first line of a row in the stack of a narrow pane: its provider cell,
/// and the row's "…" at the end of it where it has one. A stack has no
/// columns to keep, so a row with no menu keeps no room for one.
fn first_line(cell: Div, menu: Option<AnyElement>) -> Div {
    div()
        .flex()
        .items_start()
        .gap_2()
        .child(cell.flex_1().min_w_0())
        .children(menu)
}

/// The quiet line of a kind signed in that no stage uses, with the link
/// that opens Build: `no stage uses it yet · Build →`.
fn unstaged_line(
    kind: &str,
    label: Option<&str>,
    palette: Palette,
    cx: &mut Context<Footplate>,
) -> AnyElement {
    let words = match label {
        Some(label) => format!("{label}: {UNSTAGED} \u{b7}"),
        None => format!("{UNSTAGED} \u{b7}"),
    };
    let selector = format!("providers unstaged {kind}");
    div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_wrap()
        .items_baseline()
        .gap_x(px(4.))
        .child(meta_line(words, palette))
        .child(
            link_word(
                format!("providers build {kind}"),
                BUILD_LINK.into(),
                palette,
            )
            .on_click(cx.listener(|this, _, window, cx| this.providers_build(window, cx))),
        )
        .into_any_element()
}

/// The yard's refusal of a kind's step, quiet, in its own words.
fn refused_line(kind: &str, line: &str, palette: Palette) -> AnyElement {
    let selector = format!("providers refused {kind}");
    meta_line(line.to_string(), palette)
        .debug_selector(move || selector.clone())
        .into_any_element()
}

/// A row's extras as drawn under its name: each step's control on a line of
/// its own, then the lines.
fn extras_drawn(
    extras: &[Extra],
    out: bool,
    palette: Palette,
    cx: &mut Context<Footplate>,
) -> Vec<AnyElement> {
    let steps = extras
        .iter()
        .filter(|extra| matches!(extra, Extra::Step { .. }))
        .count();
    extras
        .iter()
        .map(|extra| match extra {
            Extra::Step { kind, label, next } => {
                let words = match steps {
                    1 => next.step.label().to_string(),
                    _ => format!("Sign in {label} again"),
                };
                div()
                    .mt_1()
                    .flex()
                    .child(step_control(kind, next, words, out, palette, cx))
                    .into_any_element()
            }
            Extra::Unstaged { kind, label } => unstaged_line(kind, label.as_deref(), palette, cx),
            Extra::Refused { kind, line } => refused_line(kind, line, palette),
        })
        .collect()
}

/// A row of a kind the yard can bring in and does not run, under "Not in
/// use": its state, what needs the person of it (a sign-in lost) and what
/// the yard said to its last step.
struct Offer<'a> {
    kind: &'a ProviderKind,
    state: RowState,
    needs: Vec<&'a Need<'a>>,
    refused: Option<&'a str>,
    /// What the kind can take now behind the row's "…": Remove sign-in where
    /// it is signed in, since no group runs it.
    menu: Option<Menu>,
}

/// An offer's provider cell: a hollow lamp (the accent's where its sign-in
/// was lost), the maker quiet, and under it how the kind signs in, or the
/// cause in the accent; and what the yard said to its last step.
fn offer_cell<Tz: TimeZone>(
    offer: &Offer<'_>,
    providers: &Providers,
    now: &DateTime<Tz>,
    palette: Palette,
) -> Div
where
    Tz::Offset: Display,
{
    let kind = offer.kind;
    let name = match kind.provider.is_empty() {
        true => label(kind).to_string(),
        false => kind.provider.clone(),
    };
    let word = kind.kind.clone();
    let under = match offer.needs.is_empty() {
        true => {
            let ways = ways_words(&kind.ways);
            (!ways.is_empty()).then(|| {
                let word = word.clone();
                meta_line(ways.to_string(), palette)
                    .debug_selector(move || format!("providers ways {word}"))
            })
        }
        false => Some(
            div()
                .debug_selector({
                    let word = word.clone();
                    move || format!("providers cause {word}")
                })
                .mt(px(1.))
                .text_size(rems(TYPE_META))
                .font_weight(FontWeight::MEDIUM)
                .text_color(palette.text_accent)
                .child(cause_line(&offer.needs, providers, now)),
        ),
    };
    let state = match offer.needs.is_empty() {
        true => Lamp::Off,
        false => Lamp::Needs,
    };
    div()
        .flex()
        .items_start()
        .gap(px(LAMP_GAP))
        .min_w_0()
        .child(lamp(state, palette).mt(px(5.)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .debug_selector({
                            let word = word.clone();
                            move || format!("providers offer name {word}")
                        })
                        .text_size(rems(TYPE_LABEL))
                        .text_color(palette.faint)
                        .child(name),
                )
                .children(under)
                .children(
                    offer
                        .refused
                        .map(|line| refused_line(&kind.kind, line, palette)),
                ),
        )
}

/// An offer's steps: the three lamps with their words, installed, signed in
/// and in use, each green where it is so, the next step's in the accent's
/// outline and the rest hollow; then the step's control, or, where the kind
/// is signed in and no stage uses it, that line with its way to Build.
fn offer_steps(offer: &Offer<'_>, out: bool, palette: Palette, cx: &mut Context<Footplate>) -> Div {
    let kind = &offer.kind.kind;
    let state = &offer.state;
    let next_lamp = state.next.as_ref().and_then(|next| match next.step {
        ProviderStep::Install => Some(0),
        ProviderStep::SignIn | ProviderStep::SignInAgain => Some(1),
        // The menu's steps are never the next one, and no lamp is theirs.
        ProviderStep::Off | ProviderStep::On | ProviderStep::Remove => None,
    });
    let lamps = [
        ("installed", state.installed),
        ("signed in", state.signed_in),
        ("in use", state.in_use),
    ]
    .into_iter()
    .enumerate()
    .map(|(n, (words, lit))| {
        let shown = match (next_lamp == Some(n), lit) {
            (true, _) => Lamp::Next,
            (false, true) => Lamp::Ok,
            (false, false) => Lamp::Off,
        };
        let selector = format!("providers lamp {kind} {words}");
        div()
            .debug_selector(move || selector.clone())
            .flex_none()
            .flex()
            .items_center()
            .gap(px(5.))
            .child(lamp(shown, palette))
            .child(
                div()
                    .text_size(rems(TYPE_META))
                    .text_color(match lit {
                        true => palette.text,
                        false => palette.faint,
                    })
                    .whitespace_nowrap()
                    .child(words),
            )
    });
    let control = match (&state.next, state.unstaged) {
        (Some(next), _) => Some(step_control(
            kind,
            next,
            next.step.label().to_string(),
            out,
            palette,
            cx,
        )),
        (None, true) => Some(unstaged_line(kind, None, palette, cx)),
        (None, false) => None,
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(14.))
        .gap_y(px(6.))
        .min_w_0()
        .children(lamps)
        .children(control)
}

/// An offer's harness: the kind's chip, and where it is not installed, that
/// the yard can install it here.
fn offer_harness(offer: &Offer<'_>, palette: Palette) -> Div {
    let kind = offer.kind;
    let name = kind.kind.clone();
    div()
        .flex()
        .flex_col()
        .gap_1()
        .min_w_0()
        .child(div().flex().child(chip(
            format!("providers chip {name}"),
            label(kind).to_string(),
            false,
            palette,
        )))
        .when(kind.installed == Some(false), |el| {
            el.child(
                meta_line(INSTALLS_HERE.to_string(), palette)
                    .debug_selector(move || format!("providers installs {name}")),
            )
        })
}

/// The ledger's usage cell: a line for each window of each answer, a login's
/// name over its windows where the row has several answers (in words, never
/// the hash of a key), "usage not read" where the source could not read one
/// (its words behind the pointer), "no limits known" where the answers tell
/// of no window, and where the row has no answer, what no source reads.
fn usage_cell<Tz: TimeZone>(
    row: &Ledger<'_>,
    reset: bool,
    now: &DateTime<Tz>,
    palette: Palette,
) -> Div
where
    Tz::Offset: Display,
{
    let mut column = div().flex().flex_col().gap(px(5.)).min_w_0();
    let logins = row.limits.len() > 1;
    for (at, limits) in row.limits.iter().enumerate() {
        let word = limits.provider.clone();
        let named = |what: &str| format!("providers {what} {word} {at}");
        if logins {
            let selector = named("login");
            column = column.child(
                meta_line(login_words(&limits.login).to_string(), palette)
                    .debug_selector(move || selector.clone()),
            );
        }
        // A failed read: the person's words, and the source's whole behind
        // the pointer, as they came. They are not read for a cause.
        if !limits.unknown.is_empty() {
            let selector = named("unknown");
            let words = limits.unknown.clone();
            column = column.child(
                div()
                    .id(SharedString::from(selector.clone()))
                    .debug_selector(move || selector.clone())
                    .text_size(rems(TYPE_META))
                    .text_color(palette.faint)
                    .tooltip(move |_, cx| cx.new(|_| RailTip(words.clone())).into())
                    .child(USAGE_NOT_READ),
            );
        }
        for (n, window) in limits.windows.iter().enumerate() {
            let shown = window_row(window, now);
            if shown.label.is_empty() && shown.percent.is_none() && shown.reset.is_empty() {
                continue;
            }
            column = column.child(window_line(
                &shown,
                format!("{} {n}", named("window")),
                reset,
                palette,
            ));
        }
    }
    if no_limits_known(&row.limits, now) {
        let selector = format!("providers no limits {}", row.head);
        column = column
            .child(meta_line(NO_LIMITS.to_string(), palette).debug_selector(move || selector));
    }
    if row.limits.is_empty() {
        for kind in &row.unread {
            let selector = format!("providers usage {}", kind.kind);
            column = column
                .child(meta_line(no_usage_line(kind), palette).debug_selector(move || selector));
        }
    }
    column
}

/// A kind's chip in a row, in the accent's outline where the row's need is
/// about it, with `words` beside it, and the models its agent lists behind
/// the pointer where it lists any.
fn kind_chip(kind: &ProviderKind, needs: &[&Need], words: String, palette: Palette) -> Div {
    let name = kind.kind.clone();
    let hot = needs.iter().any(|need| concerns(need, kind));
    let chip = chip(
        format!("providers chip {name}"),
        label(kind).to_string(),
        hot,
        palette,
    );
    let chip = match models_line(kind) {
        (models, true) => div()
            .id(SharedString::from(format!("providers chip tip {name}")))
            .flex_none()
            .tooltip(move |_, cx| cx.new(|_| RailTip(models.clone())).into())
            .child(chip)
            .into_any_element(),
        (_, false) => chip.into_any_element(),
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(4.))
        .child(chip)
        .when(!words.is_empty(), |el| {
            el.child(meta_line(words, palette).debug_selector({
                let name = name.clone();
                move || format!("providers uses {name}")
            }))
        })
}

/// The ledger's harness cell: for each kind that reaches the provider, its
/// chip with how many groups and crew members burn the provider by it and
/// how many models its agent lists, the models themselves behind the
/// pointer: a list of them in the column broke names mid-word and stood a
/// row a screen tall. A kind that lists none says why under its chip, since
/// that is a cause and not a list.
fn harness_cell(row: &Ledger<'_>, palette: Palette) -> Div {
    let mut column = div().flex().flex_col().gap_2().min_w_0();
    let Some(block) = row.block else {
        return column;
    };
    for kind in &block.kinds {
        let name = kind.kind.clone();
        let why = (!kind.models_unknown.is_empty()).then(|| {
            let name = name.clone();
            meta_line(models_line(kind).0, palette)
                .debug_selector(move || format!("providers models {name}"))
        });
        column = column.child(
            div()
                .debug_selector(move || format!("providers kind {name}"))
                .flex()
                .flex_col()
                .gap_1()
                .child(kind_chip(
                    kind,
                    &row.needs,
                    chip_words(block, kind),
                    palette,
                ))
                .children(why),
        );
    }
    column
}

/// A row of the providers card, tinted with the accent's bar at its left
/// edge where it needs the person, and parted from the next by a hairline.
fn ledger_shell(row: &Ledger<'_>, last: bool, palette: Palette) -> Div {
    let selector = match (row.block, row.needs.first()) {
        (None, Some(need)) => format!("providers need {}", need_key(need)),
        _ => format!("providers block {}", row.head),
    };
    let needs = !row.needs.is_empty();
    div()
        .debug_selector(move || selector.clone())
        .relative()
        .px_4()
        .py(px(11.))
        .when(!last, |el| el.border_b_1().border_color(palette.line))
        .when(needs, |el| {
            el.bg(tint(palette)).child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .w(px(2.))
                    .bg(palette.accent),
            )
        })
}

/// One part of the assignments: a card with its head and subtitle, then a
/// table of its rows under the columns' names, each with its lamp and, at
/// its end, its state where it is paused. The table keeps [`TABLE_MIN`] and
/// scrolls sideways in a pane narrower than that.
fn assigned_part(
    part: (&'static str, &'static str, &'static str),
    rows: Vec<Use<'_>>,
    providers: &Providers,
    paused: &[&str],
    mono: Option<&SharedString>,
    palette: Palette,
) -> Div {
    let (words, key, subtitle) = part;
    // A cell of a fixed width, so that the columns line up down the rows
    // and under the head's words.
    let cell = |width: f32| div().flex_none().w(rems(width));
    let head = div()
        .debug_selector(move || format!("providers assignments head {key}"))
        .flex()
        .items_baseline()
        .gap_2()
        .px_4()
        .py_2()
        .border_b_1()
        .border_color(palette.line)
        .text_size(rems(TYPE_META))
        .text_color(palette.faint)
        .child(cell(NAME_WIDTH).child("Name"))
        .child(cell(PROVIDER_WIDTH).child("Provider"))
        .child(cell(HARNESS_WIDTH).child("Harness"))
        .child(div().flex_1().min_w_0().child("Model"))
        .child(cell(STATE_WIDTH));
    let mut table = div().flex().flex_col().child(head);
    let count = rows.len();
    for (n, used) in rows.into_iter().enumerate() {
        let selector = format!("providers assignment {} {}", used.kind.kind, used.name);
        let model_selector = format!("{selector} model");
        let name_selector = format!("{selector} name");
        let state_selector = format!("{selector} state");
        // A crew member is never paused: the status lists groups.
        let stopped = key == "groups" && paused.contains(&used.name);
        let ink = match stopped {
            true => palette.faint,
            false => palette.text,
        };
        let default = used.model.is_empty();
        let mut model_words = div()
            .debug_selector(move || model_selector.clone())
            .child(used.model_words().to_string());
        // A model is typed as the yard's config has it: the code role, in
        // the ink. The harness's default is words, in the meta, quiet.
        model_words = match (default, mono) {
            (true, _) => model_words
                .text_size(rems(TYPE_META))
                .text_color(palette.faint),
            (false, Some(mono)) => model_words
                .text_size(rems(TYPE_CODE))
                .text_color(ink)
                .font_family(mono.clone()),
            (false, None) => model_words.text_size(rems(TYPE_CODE)).text_color(ink),
        };
        // The provider as its maker, quiet, or a dash where the use names
        // none.
        let provider = cell(PROVIDER_WIDTH)
            .text_size(rems(TYPE_BODY))
            .text_color(palette.faint)
            .child(
                used.provider_words(providers)
                    .unwrap_or(NO_PROVIDER)
                    .to_string(),
            );
        // The name never wraps: past what the cell holds it ends in an
        // ellipsis, and the whole name is under the pointer.
        let whole = used.name.to_string();
        let state = match stopped {
            true => Lamp::Paused,
            false => Lamp::Ok,
        };
        let name = cell(NAME_WIDTH)
            .id(SharedString::from(name_selector.clone()))
            .debug_selector(move || name_selector.clone())
            .flex()
            .items_center()
            .gap(px(LAMP_GAP))
            .text_size(rems(TYPE_BODY))
            .text_color(ink)
            .whitespace_nowrap()
            .overflow_hidden()
            .child(lamp(state, palette))
            .child(div().min_w_0().child(shorten(used.name, NAME_CHARS)))
            .tooltip(move |_, cx| cx.new(|_| RailTip(whole.clone())).into());
        table = table.child(
            div()
                .debug_selector(move || selector.clone())
                .flex()
                .items_center()
                .gap_2()
                .px_4()
                .py(px(6.))
                .when(n + 1 < count, |el| {
                    el.border_b_1().border_color(palette.line)
                })
                .child(name)
                .child(provider)
                .child(
                    cell(HARNESS_WIDTH)
                        .text_size(rems(TYPE_BODY))
                        .text_color(ink)
                        .child(label(used.kind).to_string()),
                )
                .child(model_words.flex_1().min_w_0())
                .child(
                    cell(STATE_WIDTH)
                        .text_size(rems(TYPE_META))
                        .text_color(palette.faint)
                        .whitespace_nowrap()
                        .when(stopped, |el| {
                            el.debug_selector(move || state_selector.clone())
                                .child(PAUSED_STATE)
                        }),
                ),
        );
    }
    card(
        format!("providers assignments {key}"),
        words,
        subtitle,
        None,
        palette,
    )
    .child(
        div()
            .id(SharedString::from(format!("providers table {key}")))
            .flex()
            .flex_none()
            .overflow_x_scroll()
            .child(table.flex_1().min_w(rems(TABLE_MIN))),
    )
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

    /// The menu of the row `key` stands open under it, or shuts again: one
    /// at a time, as the yard card's does.
    pub(crate) fn toggle_providers_menu(&mut self, key: &str, cx: &mut Context<Self>) {
        match self.providers_menu.as_deref() == Some(key) {
            true => self.providers_menu = None,
            false => self.providers_menu = Some(key.to_string()),
        }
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
        let now = chrono::Utc::now();
        let dot = marked(live, model.providers_needing(&now).len());
        let entries = ProvidersEntry::ALL.map(|entry| {
            let id = format!("providers entry {}", entry.name().to_lowercase());
            row_shell(id, self.providers_entry == entry, palette)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.providers_entry = entry;
                    // A menu stands under its row: it stays with the entry.
                    this.providers_menu = None;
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

    /// The chosen entry's pane, beside the list column and to the window's
    /// right edge, as a mode's pane stands beside its list (Decide's
    /// Grants): a head with the entry's name and its counts as pills at the
    /// right, then what the yard last read of its providers as the entry
    /// shows it, as one column that scrolls. It starts at the window's top
    /// as a mode's pane does, its head in the title bar's strip: the column
    /// beside it has the band that keeps the traffic lights clear. It has no
    /// way back of its own: esc, the rail's item, the gear, a mode or a row
    /// shut the view; and no foot. `pane` is its width in pixels and `rem`
    /// the window's rem, which choose the providers' table or, where the
    /// table has no room, as at the window's floor, a stack for each.
    pub(crate) fn talk_providers(
        &self,
        model: &Model,
        pane: f32,
        rem: f32,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let now = chrono::Local::now();
        let needing = model.providers_needing(&now.with_timezone(&Utc));
        let providers = model.providers();
        let status = model.provider_status();
        let paused: Vec<&str> = status
            .iter()
            .flat_map(|status| &status.paused)
            .map(|paused| paused.group.as_str())
            .collect();
        // The head's counts: on "Providers" those in use, those that need the
        // person and the groups paused; on "Assignments" the groups working
        // and those paused. A count of nothing is not drawn, but for the
        // first, which says what the pane is of.
        let narrow = !ledger_fits(pane, rem);
        let mut pills = Vec::new();
        match self.providers_entry {
            ProvidersEntry::Providers => {
                if let Some(providers) = providers {
                    pills.push(pill(
                        "providers pill in use",
                        format!("{} in use", blocks(providers).len()),
                        true,
                        false,
                        palette,
                    ));
                }
                if !needing.is_empty() {
                    pills.push(pill(
                        "providers pill needs",
                        format!("{} need you", needing.len()),
                        false,
                        true,
                        palette,
                    ));
                }
            }
            ProvidersEntry::Assignments => {
                if let Some(providers) = providers {
                    let (groups, _) = assignments(providers);
                    let working = groups
                        .iter()
                        .filter(|used| !paused.contains(&used.name))
                        .count();
                    // The narrow pane's head has room for the count alone.
                    let words = match narrow {
                        true => format!("{working} working"),
                        false => format!("{} working", counted(working, "group", "groups")),
                    };
                    pills.push(pill("providers pill working", words, true, false, palette));
                }
            }
        }
        // The narrow pane's head has no room for a third pill on
        // "Providers", and the paused groups are the other entry's to show.
        let crowded = narrow && self.providers_entry == ProvidersEntry::Providers;
        if !paused.is_empty() && !crowded {
            pills.push(pill(
                "providers pill paused",
                format!("{} paused", paused.len()),
                false,
                false,
                palette,
            ));
        }
        let head = div()
            .h(px(PANE_HEAD))
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .when(narrow, |el| el.px(px(14.)))
            .when(!narrow, |el| el.px_6())
            .border_b_1()
            .border_color(palette.line)
            .child(
                div()
                    .debug_selector(|| "providers head".to_string())
                    .flex_none()
                    .text_size(rems(TYPE_TITLE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.providers_entry.name()),
            )
            .child(div().flex_1())
            .children(pills);
        // Each entry's body has an id of its own, so that a scroll in one is
        // not carried to the other.
        let mut body = div()
            .id(("providers pane", self.providers_entry as usize))
            .debug_selector(|| "providers pane".to_string())
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_y_scroll()
            .when(narrow, |el| el.px(px(14.)).py_4())
            .when(!narrow, |el| el.px_6().py_5())
            .flex()
            .flex_col()
            .gap_4();
        // The quiet line, over what was read or alone before any read; and
        // a read that failed says so over what it left, in the Line
        // window's way: plain words, no red.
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
        if let Some(notice) = model.provider_status_notice() {
            body = body.child(quiet(
                "providers status notice",
                notice.to_string(),
                palette,
            ));
        }
        // What the status says needs the person stands before the yard has
        // answered `Providers`, which runs its agents and takes its time:
        // the rail's dot says so already.
        body = match (self.providers_entry, providers) {
            (ProvidersEntry::Providers, providers) => providers_available(
                body,
                model,
                &needing,
                providers,
                status,
                narrow,
                self.providers_menu.as_deref(),
                palette,
                cx,
            ),
            (ProvidersEntry::Assignments, Some(providers)) => {
                providers_assigned(body, providers, &paused, palette, cx)
            }
            (ProvidersEntry::Assignments, None) => body,
        };
        div()
            .debug_selector(|| "providers content".to_string())
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .children(self.reconnect_strip(palette))
            .child(head)
            .child(body)
    }

    /// A row's "Build →": Build opens on the flow a bead was last opened
    /// from, else on the first line's first flow, and its own depot picker
    /// moves it from there. Nothing is asked of the yard but what Build
    /// reads.
    pub(crate) fn providers_build(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(flow) = self.model.as_ref().and_then(Model::providers_build) else {
            return;
        };
        self.select(flow, window, cx);
        self.set_flow_view(FlowView::Build, cx);
    }
}

/// The "Providers" entry's rows: one card of the providers, a row for each
/// that a kind in use reaches with what needs the person on it, its usage
/// windows and the kinds that reach it, under a row of its own for each
/// thing that needs the person and stands in no provider's row; then, under
/// a "Not in use" divider, a row for each kind the yard can bring in, with
/// its three lamps and its next step; and the kinds it cannot on a line
/// under the card. Before the read of `Providers`, the card holds those rows
/// of their own alone, which the status says. Where the pane is `narrow` the
/// card is a stack for each row instead of a table. `open` is the key of the
/// row whose "…" menu stands open under it, if one does.
#[allow(clippy::too_many_arguments)]
fn providers_available(
    body: Stateful<Div>,
    model: &Model,
    needing: &[Need<'_>],
    providers: Option<&Providers>,
    status: Option<&ProviderStatus>,
    narrow: bool,
    open: Option<&str>,
    palette: Palette,
    cx: &mut Context<Footplate>,
) -> Stateful<Div> {
    let now = chrono::Local::now();
    let none = Providers::default();
    let known = providers.unwrap_or(&none);
    let blocks = blocks(known);
    let cards = model.step_cards();
    let out = model.provider_step_out().is_some();
    let offers: Vec<Offer> = not_in_use(known)
        .into_iter()
        .map(|kind| {
            let state = row_state(kind, needing, status, &cards);
            // No group runs a kind that has a row here, and it is the row's
            // alone: its items need not name it.
            let items = (state.menu.iter().cloned())
                .map(|next| MenuItem::of(kind, next, false))
                .collect();
            Offer {
                kind,
                menu: Menu::of(format!("offer {}", kind.kind), items),
                state,
                needs: needing
                    .iter()
                    .filter(
                        |need| matches!(need, Need::SignedOut { kind: out, .. } if *out == kind.kind),
                    )
                    .collect(),
                refused: model.provider_step_refused(&kind.kind),
            }
        })
        .collect();
    let (by_block, alone) = needs_by_block(&blocks, needing, known, status);
    // A sign-in lost of a kind that has a row under "Not in use" stands in
    // that row, and not in one of its own as well.
    let alone = alone.into_iter().filter(|need| {
        !matches!(need, Need::SignedOut { kind, .. }
            if offers.iter().any(|offer| offer.kind.kind == *kind))
    });
    let mut rows: Vec<Ledger> = alone
        .map(|need| {
            let mut extras = Vec::new();
            if let Need::SignedOut { kind, .. } = need {
                extras.push(Extra::Step {
                    kind: kind.to_string(),
                    label: need_head(need, known).to_string(),
                    next: next(kind, ProviderStep::SignInAgain, &cards),
                });
                if let Some(line) = model.provider_step_refused(kind) {
                    extras.push(Extra::Refused {
                        kind: kind.to_string(),
                        line: line.to_string(),
                    });
                }
            }
            Ledger {
                head: need_head(need, known),
                block: None,
                needs: vec![need],
                limits: Vec::new(),
                unread: Vec::new(),
                extras,
                menu: None,
            }
        })
        .collect();
    for (block, needs) in blocks.iter().zip(by_block) {
        // What the row offers of its kinds: "Sign in again" for each whose
        // sign-in was lost, the line of each signed in that no stage uses,
        // what the yard said to a kind's last step, and in its menu what
        // each can take now.
        let several = block.kinds.len() > 1;
        let mut extras = Vec::new();
        let mut items = Vec::new();
        for kind in &block.kinds {
            let state = row_state(kind, needing, status, &cards);
            let named = names_kind(block, kind, &blocks);
            items.extend(
                state
                    .menu
                    .into_iter()
                    .map(|next| MenuItem::of(kind, next, named)),
            );
            if let Some(next) = state
                .next
                .filter(|next| next.step == ProviderStep::SignInAgain)
            {
                extras.push(Extra::Step {
                    kind: kind.kind.clone(),
                    label: label(kind).to_string(),
                    next,
                });
            }
            if state.unstaged {
                extras.push(Extra::Unstaged {
                    kind: kind.kind.clone(),
                    label: several.then(|| label(kind).to_string()),
                });
            }
            if let Some(line) = model.provider_step_refused(&kind.kind) {
                extras.push(Extra::Refused {
                    kind: kind.kind.clone(),
                    line: line.to_string(),
                });
            }
        }
        rows.push(Ledger {
            head: block.head(),
            block: Some(block),
            needs,
            limits: status
                .map(|status| block_limits(block, status))
                .unwrap_or_default(),
            unread: block
                .kinds
                .iter()
                .copied()
                .filter(|kind| status.is_some_and(|status| unread_by_sources(status, kind)))
                .collect(),
            extras,
            menu: Menu::of(format!("block {}", block.id()), items),
        });
    }
    let mut body = body;
    if !narrow && providers.is_some() {
        body = body.child(quiet("providers explain", EXPLAIN.to_string(), palette));
    }
    if !rows.is_empty() || !offers.is_empty() {
        let count = rows.len();
        let mut table = match narrow {
            true => card(
                "providers card".to_string(),
                "Providers",
                "what the yard burns",
                None,
                palette,
            ),
            false => card(
                "providers card".to_string(),
                "Providers",
                "where the models and the bill live",
                // The key reads the bars of the rows in use: with none, no
                // bar stands to read.
                (!rows.is_empty()).then(|| bar_key(palette)),
                palette,
            ),
        };
        // A cell of the table's fixed columns: the provider's and the
        // harness's, with the usage between them taking the rest.
        let column = |width: f32| div().flex_none().w(rems(width));
        if !narrow {
            // The middle column holds the usage windows of the rows in use,
            // and the steps of the rows under "Not in use".
            let middle = match (rows.is_empty(), offers.is_empty()) {
                (false, true) => "Usage windows",
                (false, false) => "Usage windows \u{b7} or steps to in use",
                (true, _) => "Steps to in use",
            };
            table = table.child(
                div()
                    .debug_selector(|| "providers columns".to_string())
                    .flex()
                    .gap_4()
                    .px_4()
                    .py_2()
                    .border_b_1()
                    .border_color(palette.line)
                    .text_size(rems(TYPE_META))
                    .text_color(palette.faint)
                    .child(column(LEDGER_PROVIDER).child("Provider"))
                    .child(div().flex_1().min_w_0().child(middle))
                    .child(column(LEDGER_HARNESS).child("Harness \u{b7} models it lists")),
            );
        }
        for (n, row) in rows.iter().enumerate() {
            let shell = ledger_shell(row, n + 1 == count && offers.is_empty(), palette);
            let extras = extras_drawn(&row.extras, out, palette, cx);
            let cell = provider_cell(row, narrow, known, &now, extras, palette);
            // The row's "…", and its menu under the columns where it is open.
            let opened = (row.menu.as_ref()).filter(|menu| open == Some(menu.key.as_str()));
            let button = menu_button(
                row.menu.as_ref(),
                opened.is_some(),
                format!("Steps for {}", row.head),
                palette,
                cx,
            );
            let panel = opened.map(|menu| menu_panel(menu, out, palette, cx));
            table = table.child(match narrow {
                false => shell
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap_4()
                            .child(column(LEDGER_PROVIDER).child(cell))
                            .child(usage_cell(row, true, &now, palette).flex_1())
                            .child(harness_column(harness_cell(row, palette), button)),
                    )
                    .children(panel.map(|panel| panel.mt_2())),
                // The narrow pane: the name and the cause, with the "…" at
                // the line's end, then the windows with no reset, then each
                // kind's chip with how many models it lists in place of the
                // list, both under the name.
                true => {
                    let indent = px(ROW_LAMP + LAMP_GAP);
                    let usage = usage_cell(row, false, &now, palette);
                    let kinds = row.block.map(|block| {
                        div().flex().flex_wrap().gap_2().children(
                            block.kinds.iter().map(|kind| {
                                kind_chip(kind, &row.needs, models_count(kind), palette)
                            }),
                        )
                    });
                    shell
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(first_line(cell, button))
                        .child(usage.ml(indent))
                        .children(kinds.map(|kinds| kinds.ml(indent)))
                        .children(panel)
                }
            });
        }
        if !offers.is_empty() {
            // The divider: where the rows in use end and the kinds the yard
            // can bring in start, on the window's ground.
            table = table.child(
                div()
                    .debug_selector(|| "providers not in use".to_string())
                    .px_4()
                    .py(px(6.))
                    .bg(palette.ground)
                    .when(count > 0, |el| el.border_t_1())
                    .border_b_1()
                    .border_color(palette.line)
                    .text_size(rems(TYPE_META))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(palette.faint)
                    .child(NOT_IN_USE),
            );
        }
        let offered = offers.len();
        for (n, offer) in offers.iter().enumerate() {
            let word = offer.kind.kind.clone();
            let needs = !offer.needs.is_empty();
            let shell = div()
                .debug_selector(move || format!("providers offer {word}"))
                .relative()
                .px_4()
                .py(px(9.))
                .when(n + 1 < offered, |el| {
                    el.border_b_1().border_color(palette.line)
                })
                .when(needs, |el| {
                    el.bg(tint(palette)).child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left_0()
                            .w(px(2.))
                            .bg(palette.accent),
                    )
                });
            let cell = offer_cell(offer, known, &now, palette);
            let steps = offer_steps(offer, out, palette, cx);
            let harness = offer_harness(offer, palette);
            let opened = (offer.menu.as_ref()).filter(|menu| open == Some(menu.key.as_str()));
            let button = menu_button(
                offer.menu.as_ref(),
                opened.is_some(),
                format!("Steps for {}", label(offer.kind)),
                palette,
                cx,
            );
            let panel = opened.map(|menu| menu_panel(menu, out, palette, cx));
            table = table.child(match narrow {
                false => shell
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(column(LEDGER_PROVIDER).child(cell))
                            .child(steps.flex_1())
                            .child(harness_column(harness, button)),
                    )
                    .children(panel.map(|panel| panel.mt_2())),
                true => {
                    let indent = px(ROW_LAMP + LAMP_GAP);
                    shell
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(first_line(cell, button))
                        .child(steps.ml(indent))
                        .child(harness.ml(indent))
                        .children(panel)
                }
            });
        }
        body = body.child(table);
    }
    if let Some(providers) = providers {
        let idle = idle(providers);
        if !idle.is_empty() {
            body = body.child(quiet("providers idle", idle_line(&idle), palette).mx(px(2.)));
        }
        if providers.kinds.is_empty() {
            body = body.child(quiet(
                "providers none",
                "The yard names no harness kinds".to_string(),
                palette,
            ));
        }
    }
    body
}

/// The "Assignments" entry from one read: a card of the groups that run a
/// harness kind, then one of the crew members, each a table with the
/// columns' names, a group the person paused quiet with its state at the
/// row's end, and a part with no rows left out. Where none runs one, one
/// quiet line.
fn providers_assigned(
    body: Stateful<Div>,
    providers: &Providers,
    paused: &[&str],
    palette: Palette,
    cx: &mut Context<Footplate>,
) -> Stateful<Div> {
    let (groups, crew) = assignments(providers);
    if groups.is_empty() && crew.is_empty() {
        return body.child(quiet(
            "providers assignments none",
            "No group or crew member runs a harness kind".to_string(),
            palette,
        ));
    }
    let mono = select::mono(cx);
    let parts = [
        (
            ("Groups", "groups", "a name, a provider, a harness, a model"),
            groups,
        ),
        (("Crew", "crew", "the yard\u{2019}s named members"), crew),
    ];
    body.children(
        parts
            .into_iter()
            .filter(|(_, rows)| !rows.is_empty())
            .map(|(part, rows)| {
                assigned_part(part, rows, providers, paused, mono.as_ref(), palette)
            }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{LimitsKind, PausedGroup, ProviderName};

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
            routed: true,
        }
    }

    fn maker(name: &str, label: &str) -> ProviderName {
        ProviderName {
            name: name.into(),
            label: label.into(),
        }
    }

    /// A kind the yard can bring in, as it says it: installed or not, a file
    /// to fetch, the ways it signs in, and how it is signed in.
    fn bringable(installed: bool, fetch: bool, signed_in: &str) -> ProviderKind {
        ProviderKind {
            installed: Some(installed),
            fetch,
            ways: vec!["ChatGPT".into(), "API key".into()],
            signed_in: signed_in.into(),
            ..kind("codex", "Codex", "OpenAI", false)
        }
    }

    /// A card that stands open for a step, as the yard marks it.
    fn card(kind: &str, step: &str, ask: u64) -> StepCard {
        StepCard {
            kind: kind.into(),
            step: step.into(),
            bead: "yard-providers".into(),
            ask,
        }
    }

    /// Each row's next step is the first that applies, its lamps are the
    /// yard's three words, and a step whose card is open names it, so that
    /// the row says "in Decide" and opens that card.
    #[test]
    fn a_row_offers_the_first_step_that_applies_and_the_card_that_stands_for_it() {
        let none: [Need; 0] = [];
        // Not installed, with a file to fetch: Install.
        let state = row_state(&bringable(false, true, ""), &none, None, &[]);
        assert_eq!(
            (state.installed, state.signed_in, state.in_use),
            (false, false, false)
        );
        assert_eq!(
            state.next,
            Some(Next {
                step: ProviderStep::Install,
                card: None
            })
        );
        assert!(!state.unstaged);
        // Not installed and nothing to fetch: no step.
        assert_eq!(
            row_state(&bringable(false, false, ""), &none, None, &[]).next,
            None
        );
        // Installed and not signed in: Sign in.
        let state = row_state(&bringable(true, true, ""), &none, None, &[]);
        assert!(state.installed && !state.signed_in);
        assert_eq!(state.next.unwrap().step, ProviderStep::SignIn);
        // Installed with no way to sign in: no step.
        let wayless = ProviderKind {
            ways: Vec::new(),
            ..bringable(true, true, "")
        };
        assert_eq!(row_state(&wayless, &none, None, &[]).next, None);
        // Signed in: no step.
        let state = row_state(&bringable(true, true, "key"), &none, None, &[]);
        assert!(state.signed_in);
        assert_eq!(state.next, None);
        // A sign-in lost comes first, signed in or not, and asks `sign_in`.
        let lost = [Need::SignedOut {
            kind: "codex",
            at: "",
            who: String::new(),
        }];
        let state = row_state(&bringable(true, true, "key"), &lost, None, &[]);
        assert_eq!(state.next.as_ref().unwrap().step, ProviderStep::SignInAgain);
        assert_eq!(ProviderStep::SignInAgain.word(), "sign_in");
        // Another kind's sign-in lost is not this one's.
        let others = [Need::SignedOut {
            kind: "claude",
            at: "",
            who: String::new(),
        }];
        assert_eq!(
            row_state(&bringable(true, true, "key"), &others, None, &[]).next,
            None
        );
        // A card open for the step stands for it, and one for another step
        // or kind does not.
        let cards = [
            card("codex", "sign_in", 7),
            card("claude", "install", 8),
            card("codex", "install", 9),
        ];
        let state = row_state(&bringable(false, true, ""), &none, None, &cards);
        assert_eq!(
            state.next,
            Some(Next {
                step: ProviderStep::Install,
                card: Some(("yard-providers".into(), 9))
            })
        );
        let state = row_state(&bringable(true, true, "key"), &lost, None, &cards[1..]);
        assert_eq!(state.next.unwrap().card, None);
        // No step sends `use`.
        for step in [
            ProviderStep::Install,
            ProviderStep::SignIn,
            ProviderStep::SignInAgain,
            ProviderStep::Off,
            ProviderStep::On,
            ProviderStep::Remove,
        ] {
            assert_ne!(step.word(), "use");
        }
    }

    /// A kind that groups run, as the yard says it: installed, with its ways,
    /// signed in as `signed_in` says (nothing, where it is not), and run by
    /// the groups named.
    fn run_by(signed_in: &str, groups: &[&str]) -> ProviderKind {
        ProviderKind {
            in_use: !groups.is_empty(),
            groups: groups.iter().map(|name| used(name, "", "codex")).collect(),
            ..bringable(true, true, signed_in)
        }
    }

    /// What the status says is paused: each group named, of the kind Codex.
    fn status_pausing(groups: &[&str]) -> ProviderStatus {
        ProviderStatus {
            paused: groups
                .iter()
                .map(|group| PausedGroup {
                    group: group.to_string(),
                    kind: "codex".into(),
                })
                .collect(),
            ..Default::default()
        }
    }

    /// The steps a kind's menu offers, in the order they stand, while the
    /// groups named are paused.
    fn menu_of(kind: &ProviderKind, paused: &[&str]) -> Vec<ProviderStep> {
        let status = status_pausing(paused);
        let state = row_state(kind, &[], Some(&status), &[]);
        state.menu.iter().map(|next| next.step).collect()
    }

    /// A row's menu offers what the kind can take now, from the groups the
    /// status says are paused: Turn off while a group works, Turn on once
    /// every one is paused, and with it Remove sign-in where the kind is
    /// signed in. A kind no group runs is off already, as the yard counts it,
    /// and can be signed out. No status read, or a yard from before the
    /// fields, offers none. A card open for a step stands for its item.
    #[test]
    fn a_rows_menu_offers_turn_off_turn_on_and_remove_by_what_the_status_says() {
        use ProviderStep::{Off, On, Remove};
        let groups = ["a", "b"];
        // A group works: Turn off, signed in or not, and while only some are
        // paused.
        assert_eq!(menu_of(&run_by("key", &groups), &[]), [Off]);
        assert_eq!(menu_of(&run_by("", &groups), &[]), [Off]);
        assert_eq!(menu_of(&run_by("key", &groups), &["a"]), [Off]);
        // Every group paused: Turn on, and Remove sign-in where it is signed
        // in.
        assert_eq!(menu_of(&run_by("key", &groups), &groups), [On, Remove]);
        assert_eq!(menu_of(&run_by("", &groups), &groups), [On]);
        // The status names the groups of every kind: only a kind's own count.
        assert_eq!(menu_of(&run_by("key", &["a"]), &["x", "y"]), [Off]);
        let other_kind_paused = ProviderStatus {
            paused: vec![PausedGroup {
                group: "a".into(),
                kind: "claude".into(),
            }],
            ..Default::default()
        };
        assert_eq!(
            row_state(&run_by("key", &["a"]), &[], Some(&other_kind_paused), &[])
                .menu
                .iter()
                .map(|next| next.step)
                .collect::<Vec<_>>(),
            [Off]
        );
        // No group runs it: nothing to turn on or off, and a sign-in to remove
        // where there is one.
        assert_eq!(menu_of(&run_by("key", &[]), &[]), [Remove]);
        assert!(menu_of(&run_by("", &[]), &[]).is_empty());
        // A crew member that runs the kind is no group: its groups decide,
        // and the yard says in a line which member to move.
        let crewed = ProviderKind {
            crew: vec![used("porter", "", "codex")],
            ..run_by("key", &["a"])
        };
        assert_eq!(menu_of(&crewed, &[]), [Off]);
        // Nothing is said of what is paused before the status is read, and a
        // yard from before the fields serves none of the steps.
        assert!(
            row_state(&run_by("key", &["a"]), &[], None, &[])
                .menu
                .is_empty()
        );
        let old = ProviderKind {
            installed: None,
            ..run_by("key", &["a"])
        };
        let status = status_pausing(&["a"]);
        assert!(row_state(&old, &[], Some(&status), &[]).menu.is_empty());
        // The menu is the next step's no more than the next step is the
        // menu's: a signed in kind has no next step.
        let state = row_state(&run_by("key", &["a"]), &[], Some(&status), &[]);
        assert_eq!(state.next, None);
        assert_eq!(state.menu.len(), 2);
        // A card open for a step of this kind stands for its item, and one
        // for another kind or step does not.
        let cards = [
            card("codex", "remove", 4),
            card("codex", "off", 5),
            card("claude", "on", 6),
        ];
        let state = row_state(&run_by("key", &["a"]), &[], Some(&status), &cards);
        assert_eq!(
            state.menu,
            [
                Next {
                    step: On,
                    card: None
                },
                Next {
                    step: Remove,
                    card: Some(("yard-providers".into(), 4))
                }
            ]
        );
        // What each step asks the yard for, and what its item says.
        assert_eq!(
            [Off, On, Remove].map(ProviderStep::word),
            ["off", "on", "remove"]
        );
        assert_eq!(
            [Off, On, Remove].map(ProviderStep::label),
            ["Turn off", "Turn on", "Remove sign-in"]
        );
    }

    /// A step turns the whole kind off, so its item names the kind where a
    /// bare one would not say which: in a row of several kinds, and in each
    /// row of a kind that stands in several; alone in the one row it stands
    /// in, it is bare.
    #[test]
    fn a_menu_names_the_kind_where_a_bare_step_would_not_say_which() {
        let burning = |name: &str, harness: &str, word: &str| {
            let mut run = kind(harness, harness, "", true);
            run.groups = vec![used(name, "", word)];
            run
        };
        let mut opencode = burning("a", "opencode", "claude");
        opencode.groups.push(used("b", "", "codex"));
        let mut pi = burning("c", "pi", "kimi");
        pi.groups.push(used("d", "", "glm"));
        let providers = Providers {
            kinds: vec![
                burning("e", "claude", "claude"),
                burning("f", "codex", "codex"),
                opencode,
                pi,
                burning("g", "grok", "grok"),
            ],
            ..Default::default()
        };
        let shown = blocks(&providers);
        let named = |head: &str, kind: &str| {
            let block = shown.iter().find(|block| block.head() == head).unwrap();
            let kind = providers.kinds.iter().find(|k| k.kind == kind).unwrap();
            names_kind(block, kind, &shown)
        };
        // Two kinds in one row: each named, claude and opencode alike.
        assert!(named("claude", "claude") && named("claude", "opencode"));
        assert!(named("codex", "codex") && named("codex", "opencode"));
        // One kind in two rows: named in each.
        assert!(named("kimi", "pi") && named("glm", "pi"));
        // Alone in one row: bare.
        assert!(!named("grok", "grok"));
        // The words of an item, bare and named.
        let codex = bringable(true, true, "key");
        let item = |step, named| MenuItem::of(&codex, Next { step, card: None }, named).words;
        assert_eq!(item(ProviderStep::Off, false), "Turn off");
        assert_eq!(item(ProviderStep::Off, true), "Turn off Codex");
        assert_eq!(item(ProviderStep::On, true), "Turn on Codex");
        assert_eq!(item(ProviderStep::Remove, false), "Remove sign-in");
        assert_eq!(item(ProviderStep::Remove, true), "Remove Codex sign-in");
    }

    /// A kind signed in that no route names a group of is unstaged: no group
    /// at all, or groups no route names. One not signed in is not.
    #[test]
    fn a_kind_signed_in_that_no_route_reaches_is_unstaged() {
        let none: [Need; 0] = [];
        let signed = bringable(true, true, "ChatGPT");
        assert!(row_state(&signed, &none, None, &[]).unstaged);
        let unrouted = ProviderKind {
            groups: vec![ProviderUse {
                routed: false,
                ..used("codex-workers", "", "codex")
            }],
            in_use: true,
            ..signed.clone()
        };
        let state = row_state(&unrouted, &none, None, &[]);
        assert!(state.unstaged && state.in_use);
        let routed = ProviderKind {
            groups: vec![
                ProviderUse {
                    routed: false,
                    ..used("codex-workers", "", "codex")
                },
                used("workers", "", "codex"),
            ],
            ..unrouted.clone()
        };
        assert!(!row_state(&routed, &none, None, &[]).unstaged);
        assert!(!row_state(&bringable(true, true, ""), &none, None, &[]).unstaged);
    }

    /// A yard from before the fields sends none of them: its kinds offer no
    /// step, even where the older status says a sign-in was lost; none is
    /// unstaged (every group reads as routed), none has a row under "Not in
    /// use", and the quiet line names every kind not in use.
    #[test]
    fn a_kind_from_a_yard_before_the_steps_offers_none_and_stands_in_the_quiet_line() {
        let old: Providers = serde_json::from_str(
            r#"{"kinds": [
                {"kind": "claude", "label": "Claude Code", "in_use": true,
                 "groups": [{"name": "builders"}]},
                {"kind": "codex", "label": "Codex", "in_use": false}]}"#,
        )
        .unwrap();
        // Nor does its menu, whatever the status says is paused.
        let paused = status_pausing(&["builders"]);
        for kind in &old.kinds {
            let state = row_state(kind, &[], Some(&paused), &[]);
            assert_eq!(state.next, None);
            assert!(state.menu.is_empty());
            assert!(!state.unstaged);
            assert!(!offered(kind));
        }
        let lost = [Need::SignedOut {
            kind: "claude",
            at: "",
            who: String::new(),
        }];
        let state = row_state(&old.kinds[0], &lost, None, &[]);
        assert_eq!(state.next, None);
        assert!(!state.unstaged);
        assert!(not_in_use(&old).is_empty());
        assert_eq!(idle_line(&idle(&old)), "Not in use: Codex");
        // A yard that says it can bring Codex in gives it a row, and leaves
        // the quiet line to the kinds it cannot.
        let new = Providers {
            kinds: vec![
                bringable(false, true, ""),
                kind("grok", "Grok", "xAI", false),
            ],
            ..Default::default()
        };
        assert_eq!(
            not_in_use(&new)
                .iter()
                .map(|kind| kind.kind.as_str())
                .collect::<Vec<_>>(),
            ["codex"]
        );
        assert_eq!(idle_line(&idle(&new)), "Not in use: Grok");
    }

    /// How a kind signs in, in the row's words.
    #[test]
    fn the_ways_to_sign_in_are_a_subscription_a_key_or_either() {
        let ways = |ways: &[&str]| ways.iter().map(|way| way.to_string()).collect::<Vec<_>>();
        assert_eq!(
            ways_words(&ways(&["ChatGPT", "API key"])),
            "subscription or key"
        );
        assert_eq!(
            ways_words(&ways(&[
                "Claude subscription",
                "Anthropic Console (API usage billing)"
            ])),
            "subscription"
        );
        assert_eq!(ways_words(&ways(&["API key"])), "key");
        assert_eq!(ways_words(&[]), "");
    }

    /// The line the yard writes on a step's card names its kind and step,
    /// and no other line does.
    #[test]
    fn a_step_card_is_known_by_the_line_the_yard_writes_on_it() {
        assert_eq!(
            model::step_marker(r#"provider_step: {"kind":"codex","step":"install"}"#),
            Some(("codex".into(), "install".into()))
        );
        assert_eq!(model::step_marker("requested_by: jo"), None);
        assert_eq!(model::step_marker("provider_step: nonsense"), None);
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
    /// under its label.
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
        let (groups, crew) = assignments(&providers);
        let rows = |listed: &[Use]| -> Vec<(String, String, String, Option<String>)> {
            listed
                .iter()
                .map(|row| {
                    (
                        row.kind.kind.clone(),
                        row.name.to_string(),
                        row.model_words().to_string(),
                        row.provider_words(&providers).map(str::to_string),
                    )
                })
                .collect()
        };
        let row = |kind: &str, name: &str, model: &str, provider: Option<&str>| {
            (
                kind.to_string(),
                name.to_string(),
                model.to_string(),
                provider.map(str::to_string),
            )
        };
        assert_eq!(
            rows(&groups),
            [
                row("claude", "builders", "opus", Some("Anthropic")),
                row("claude", "keepers", "harness default", Some("Anthropic")),
                row("codex", "workers", "harness default", None),
                row(
                    "opencode",
                    "sonnet-reviewers",
                    "anthropic/sonnet",
                    Some("Anthropic")
                ),
            ]
        );
        assert_eq!(
            rows(&crew),
            [
                row("claude", "yardmaster", "sonnet", Some("Anthropic")),
                row("opencode", "signalman", "harness default", None),
            ]
        );
        // A yard that runs nothing has no row in either part.
        let none = Providers::default();
        let (groups, crew) = assignments(&none);
        assert!(groups.is_empty() && crew.is_empty());
        // The word as it comes where the yard's table has no maker for it.
        let bare = Providers {
            kinds: providers.kinds.clone(),
            ..Default::default()
        };
        assert_eq!(
            assignments(&bare).0[0].provider_words(&bare),
            Some("claude")
        );

        // The models stand beside the label as they are typed, with no
        // word before them.
        assert_eq!(
            models_line(&claude),
            ("fable \u{b7} opus \u{b7} sonnet".to_string(), true)
        );
        // The agent could not list them: the yard's words, whole, as words.
        claude.models.clear();
        claude.models_unknown = "claude: not signed in".into();
        assert_eq!(
            models_line(&claude),
            ("not listed (claude: not signed in)".to_string(), false)
        );
        // Listed, and none: said as that.
        claude.models_unknown.clear();
        assert_eq!(models_line(&claude), ("none listed".to_string(), false));
        // A yard that sent no label is named by the kind.
        assert_eq!(label(&kind("codex", "", "OpenAI", true)), "codex");
    }

    /// 12:00 UTC on 8 October 2026, which the tests of the words hold times
    /// against.
    fn noon() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 10, 8, 12, 0, 0).unwrap()
    }

    fn window(label: &str, percent: Option<f64>, resets: &str) -> LimitWindow {
        LimitWindow {
            label: label.into(),
            used_percent: percent,
            resets_at: resets.into(),
            ..Default::default()
        }
    }

    fn row(provider: &str, login: &str) -> ProviderLimits {
        ProviderLimits {
            provider: provider.into(),
            login: login.into(),
            ..Default::default()
        }
    }

    fn mapped(kind: &str, provider: &str, unknown: &str) -> LimitsKind {
        LimitsKind {
            kind: kind.into(),
            provider: provider.into(),
            unknown: unknown.into(),
            ..Default::default()
        }
    }

    /// A block shows the rows of the yard's status for its provider, each
    /// once, above its kinds: a block of a provider word the rows that name
    /// the word, and a block of a maker or of a harness alone the rows of the
    /// words its kinds map to through the status's own table of kinds. Two
    /// kinds that burn or map to one word show its row once, a provider the
    /// status has no row for shows none, and a kind no source reads says so.
    #[test]
    fn a_block_shows_the_rows_of_its_provider_once_by_its_word_or_through_its_kinds() {
        let mut claude = kind("claude", "Claude Code", "Anthropic", true);
        claude.groups = vec![used("builders", "", "claude")];
        // Burns two words: it stands in the block of each.
        let mut opencode = kind("opencode", "opencode", "", true);
        opencode.groups = vec![used("a", "", "claude"), used("b", "", "moonshot")];
        // Two kinds of one maker that no use names a word for: one block, the
        // words of the status's table, both to `claude`.
        let providers = Providers {
            kinds: vec![
                claude,
                opencode,
                kind("claude-b", "Claude B", "Anthropic", true),
                kind("claude-c", "Claude C", "Anthropic", true),
                kind("kimi", "Kimi", "Moonshot", true),
                kind("pi", "pi", "", true),
            ],
            providers: vec![maker("claude", "Anthropic"), maker("moonshot", "Moonshot")],
        };
        let status = ProviderStatus {
            limits: vec![
                row("claude", "ambient"),
                row("claude", "env:3f9a"),
                row("moonshot", "ambient"),
            ],
            kinds: vec![
                mapped("claude", "claude", ""),
                mapped("claude-b", "claude", ""),
                mapped("claude-c", "claude", ""),
                mapped("kimi", "moonshot", ""),
                mapped("opencode", "", "no source of this yard says its limits"),
                mapped("pi", "", "no source of this yard says its limits"),
            ],
            ..Default::default()
        };
        let shown: Vec<(&str, Vec<(&str, &str)>)> = blocks(&providers)
            .iter()
            .map(|block| {
                (
                    block.head(),
                    block_limits(block, &status)
                        .iter()
                        .map(|row| (row.provider.as_str(), row.login.as_str()))
                        .collect(),
                )
            })
            .collect();
        assert_eq!(
            shown,
            [
                // By the word: both logins of it, each once, though two
                // kinds burn it.
                (
                    "Anthropic",
                    vec![("claude", "ambient"), ("claude", "env:3f9a")]
                ),
                ("Moonshot", vec![("moonshot", "ambient")]),
                // By the kinds: claude-b and claude-c map to one word.
                (
                    "Anthropic",
                    vec![("claude", "ambient"), ("claude", "env:3f9a")]
                ),
                ("Moonshot", vec![("moonshot", "ambient")]),
                // A harness no source reads has no row, and says so.
                ("pi", vec![]),
            ]
        );
        let all = blocks(&providers);
        // A status that has no row for the word shows none.
        let rowless = ProviderStatus {
            kinds: status.kinds.clone(),
            ..Default::default()
        };
        assert!(
            all.iter()
                .all(|block| block_limits(block, &rowless).is_empty())
        );

        // A kind says what no source reads: the kinds' own table says so,
        // and a kind it has no row for says nothing.
        let [_, opencode, _, _, _, pi] = &providers.kinds[..] else {
            panic!("six kinds");
        };
        assert!(unread_by_sources(&status, opencode));
        assert!(unread_by_sources(&status, pi));
        assert!(!unread_by_sources(&status, &providers.kinds[0]));
        assert!(!unread_by_sources(&ProviderStatus::default(), pi));
        assert_eq!(
            no_usage_line(&kind("codex", "Codex", "OpenAI", true)),
            "no source of this yard reads Codex's limits"
        );
        // A yard that sent no label is named by the kind.
        assert_eq!(
            no_usage_line(&kind("agy", "", "", true)),
            "no source of this yard reads agy's limits"
        );
    }

    /// A window says its label, the one model it counts for where it counts
    /// for one, how far it is used (the provider's percent, or what it has
    /// used of its limit, which fills its bar) and when it resets, in today's
    /// time of day or after its day as Decide heads a day; used up and the
    /// reset ahead, it says so and until when, with its bar full. What the
    /// provider leaves out is left out, and a window never says 100 until it
    /// is used up.
    #[test]
    fn a_window_says_how_far_it_is_used_and_when_it_resets_or_that_it_is_used_up_until_then() {
        let now = noon();
        let (today, tomorrow, earlier, later) = (
            "2026-10-08T14:30:00Z",
            "2026-10-09T09:30:00Z",
            "2026-10-08T09:30:00Z",
            "2026-12-04T01:27:00Z",
        );
        let counted = |used: f64, limit: f64| LimitWindow {
            used: Some(used),
            limit: Some(limit),
            ..window("weekly", None, tomorrow)
        };
        let rows = |windows: Vec<LimitWindow>| -> Vec<(String, String, String)> {
            windows
                .iter()
                .map(|window| {
                    let row = window_row(window, &now);
                    (row.label.clone(), row.amount(), row.reset)
                })
                .collect()
        };
        let row = |label: &str, amount: &str, reset: &str| {
            (label.to_string(), amount.to_string(), reset.to_string())
        };
        assert_eq!(
            rows(vec![
                window("5h", Some(46.), today),
                // The one model it counts for, after the label; a count
                // is its share of the limit.
                LimitWindow {
                    model: "Fable".into(),
                    ..counted(38., 100.)
                },
                counted(38., 50.),
                // A day further off, by its day and month, never `12-04`.
                window("weekly", Some(61.), later),
                // Used up while its reset is ahead.
                window("5h", Some(100.), today),
                LimitWindow {
                    model: "Fable".into(),
                    ..counted(100., 100.)
                },
                // Used up and its reset gone: the answer is stale, so it
                // says what it said, the day before by its word.
                window("5h", Some(100.), earlier),
                window("5h", Some(120.), "2026-10-07T09:30:00Z"),
                // Whole percents, and none says 100 that is not.
                window("5h", Some(46.4), today),
                window("5h", Some(46.5), today),
                window("5h", Some(99.6), today),
                // What the provider leaves out.
                window("5h", None, today),
                window("5h", Some(12.), ""),
                window("daily", None, ""),
            ]),
            [
                row("5h", "46%", "14:30"),
                row("weekly Fable", "38%", "9 Oct 09:30"),
                row("weekly", "76%", "9 Oct 09:30"),
                row("weekly", "61%", "4 Dec 01:27"),
                row("5h", "used up", "until 14:30"),
                row("weekly Fable", "used up", "until 9 Oct 09:30"),
                row("5h", "100%", "09:30"),
                row("5h", "120%", "Yesterday 09:30"),
                row("5h", "46%", "14:30"),
                row("5h", "47%", "14:30"),
                row("5h", "99%", "14:30"),
                row("5h", "", "14:30"),
                row("5h", "12%", ""),
                row("daily", "", ""),
            ]
        );
        // The bar: the percent's share, full past 100 or used up, and none
        // to fill where there is no percent.
        let filled = |window: LimitWindow| window_row(&window, &now).filled();
        assert_eq!(filled(window("5h", Some(46.), today)), 0.46);
        assert_eq!(filled(window("5h", Some(100.), today)), 1.);
        assert_eq!(filled(window("5h", Some(120.), earlier)), 1.);
        assert_eq!(filled(window("5h", None, today)), 0.);
        assert!(window_row(&window("5h", Some(100.), today), &now).used_up);
        assert!(!window_row(&window("5h", Some(100.), earlier), &now).used_up);
        // The day is the reader's, in the zone of `now`: late in the evening
        // of UTC is the next morning east of it.
        let east = chrono::FixedOffset::east_opt(5 * 3600 + 1800).unwrap();
        let late = east.with_ymd_and_hms(2026, 10, 9, 8, 0, 0).unwrap();
        assert_eq!(
            window_row(&window("5h", Some(46.), "2026-10-09T09:30:00Z"), &late).reset,
            "15:00"
        );

        // The target's tick: the share that has passed, whole, never past
        // the bar's end, and none where the provider says none. A window
        // used further than its target stands in the ink; one used up says
        // more than that, and one with no target or no percent is never
        // past it.
        let targeted = |percent: f64, target: f64| LimitWindow {
            target_percent: Some(target),
            ..window("weekly", Some(percent), tomorrow)
        };
        let shown = window_row(&targeted(61., 57.4), &now);
        assert_eq!((shown.target, shown.over()), (Some(57), true));
        let shown = window_row(&targeted(38., 57.), &now);
        assert_eq!((shown.target, shown.over()), (Some(57), false));
        assert!(!window_row(&targeted(57., 57.), &now).over());
        assert_eq!(window_row(&targeted(12., 140.), &now).target, Some(100));
        let used_up = LimitWindow {
            target_percent: Some(40.),
            ..window("5h", Some(100.), today)
        };
        assert!(!window_row(&used_up, &now).over());
        let shown = window_row(&window("5h", Some(46.), today), &now);
        assert_eq!((shown.target, shown.over()), (None, false));
        let shown = window_row(&targeted(0., 50.), &now);
        assert!(!shown.over());
        let unsaid = LimitWindow {
            target_percent: Some(50.),
            ..window("5h", None, today)
        };
        assert!(!window_row(&unsaid, &now).over());

        // When the yard last told: how long ago, for a quiet provider as for
        // a busy one, and nothing for a time it cannot read.
        assert_eq!(as_of_line("2026-10-08T11:55:00Z", &now), "as of 5m ago");
        assert_eq!(as_of_line("2026-10-08T11:59:40Z", &now), "as of now");
        assert_eq!(as_of_line("2026-10-08T07:00:00Z", &now), "as of 5h ago");
        assert_eq!(as_of_line("2026-10-05T12:00:00Z", &now), "as of 3d ago");
        assert_eq!(as_of_line("", &now), "");
        assert_eq!(as_of_line("long ago", &now), "");
    }

    /// Each cause says its own words under the name of its row: a sign-in
    /// lost by the kind's label, how long ago and whose session it was, a
    /// window used up by its label and until when, and a kind that lists no
    /// models by its label.
    #[test]
    fn each_cause_of_needing_the_person_says_its_own_words() {
        let now = noon();
        let providers = Providers {
            kinds: vec![kind("codex", "Codex", "OpenAI", true)],
            providers: vec![maker("claude", "Anthropic")],
        };
        let words = |need: Need| need_words(&need, &providers, &now);
        let signed_out = |kind: &'static str, who: &str| Need::SignedOut {
            kind,
            at: "2026-10-08T09:55:00Z",
            who: who.into(),
        };
        assert_eq!(
            words(signed_out("codex", "group reviewers")),
            "Codex sign-in lost 2h ago \u{b7} group reviewers"
        );
        assert_eq!(
            words(signed_out("codex", "crew yardmaster")),
            "Codex sign-in lost 2h ago \u{b7} crew yardmaster"
        );
        // A kind the read of the providers has not (or not yet) stands by
        // its word, and a session the yard names neither for says no more.
        assert_eq!(words(signed_out("kimi", "")), "kimi sign-in lost 2h ago");
        assert_eq!(
            words(Need::SignedOut {
                kind: "codex",
                at: "",
                who: String::new()
            }),
            "Codex sign-in lost"
        );
        let used_up =
            |provider: &'static str, window: &'static str, model: &'static str| Need::UsedUp {
                provider,
                window,
                model,
                resets_at: "2026-10-09T09:30:00Z",
            };
        // The row names the provider: the window says its label alone.
        assert_eq!(
            words(used_up("claude", "5h", "")),
            "5h used up until 9 Oct 09:30"
        );
        assert_eq!(
            words(used_up("claude", "weekly", "Fable")),
            "weekly Fable used up until 9 Oct 09:30"
        );
        let today = Need::UsedUp {
            provider: "codex",
            window: "5h",
            model: "",
            resets_at: "2026-10-08T14:21:00Z",
        };
        assert_eq!(words(today), "5h used up until 14:21");
        let silent = kind("opencode", "opencode", "", true);
        assert_eq!(
            words(Need::ModelsUnknown(&silent)),
            "opencode lists no models"
        );

        // The rows are keyed by what they are about: the old rows by their
        // kind, as before.
        assert_eq!(need_key(&Need::ModelsUnknown(&silent)), "opencode");
        assert_eq!(need_key(&signed_out("codex", "")), "signed out codex");
        assert_eq!(need_key(&used_up("claude", "5h", "")), "used up claude 5h");
        assert_eq!(
            need_key(&used_up("claude", "weekly", "Fable")),
            "used up claude weekly Fable"
        );

        // A row of its own is headed by the kind's label, its word where the
        // read has no such kind, or the provider by its maker.
        assert_eq!(need_head(&signed_out("codex", ""), &providers), "Codex");
        assert_eq!(need_head(&signed_out("kimi", ""), &providers), "kimi");
        assert_eq!(
            need_head(&used_up("claude", "5h", ""), &providers),
            "Anthropic"
        );
        assert_eq!(
            need_head(&used_up("moonshot", "5h", ""), &providers),
            "moonshot"
        );
        assert_eq!(
            need_head(&Need::ModelsUnknown(&silent), &providers),
            "opencode"
        );
    }

    /// What needs the person stands in the row of each provider it is
    /// about: a lost sign-in and a kind that lists no models in every block
    /// the kind stands in, a used-up window in each block that shows its
    /// provider's rows (by its word, or through the status's table of kinds
    /// for a block of a maker); what no block shows (a kind not in use or
    /// not read, a provider no use burns) stands alone. A row's cause line
    /// joins its causes' words, and a chip takes the accent for a cause about
    /// its kind alone.
    #[test]
    fn each_need_stands_in_the_rows_of_the_providers_it_is_about_and_the_rest_alone() {
        let now = noon();
        let mut claude = kind("claude", "Claude Code", "Anthropic", true);
        claude.groups = vec![used("builders", "", "claude")];
        claude.crew = vec![used("shaper", "", "claude")];
        let mut codex = kind("codex", "Codex", "OpenAI", true);
        codex.groups = vec![used("workers", "", "codex")];
        // Burns both: its causes stand in both rows.
        let mut opencode = kind("opencode", "opencode", "", true);
        opencode.groups = vec![used("a", "", "claude"), used("b", "", "codex")];
        opencode.models_unknown = "no lister".into();
        // A kind of a maker that no use names a word for: a block of the
        // maker, whose rows come through the status's table.
        let gemini = kind("gemini", "Gemini", "Google", true);
        let providers = Providers {
            kinds: vec![
                claude,
                codex,
                opencode.clone(),
                gemini,
                kind("grok", "Grok", "xAI", false),
            ],
            providers: vec![maker("claude", "Anthropic"), maker("codex", "OpenAI")],
        };
        let status = ProviderStatus {
            kinds: vec![mapped("gemini", "google", "")],
            ..Default::default()
        };
        let signed_out = |kind: &'static str| Need::SignedOut {
            kind,
            at: "2026-10-08T10:00:00Z",
            who: "crew shaper".into(),
        };
        let used_up = |provider: &'static str| Need::UsedUp {
            provider,
            window: "5h",
            model: "",
            resets_at: "2026-10-08T14:21:00Z",
        };
        let silent = &providers.kinds[2];
        let needing = vec![
            signed_out("claude"),
            // Not in use, and not read at all: rows of their own.
            signed_out("grok"),
            signed_out("kimi"),
            used_up("codex"),
            used_up("google"),
            // Burned by no use: a row of its own.
            used_up("moonshot"),
            Need::ModelsUnknown(silent),
        ];
        let blocks = blocks(&providers);
        let heads: Vec<&str> = blocks.iter().map(Block::head).collect();
        assert_eq!(heads, ["Anthropic", "OpenAI", "Google"]);
        let (by_block, alone) = needs_by_block(&blocks, &needing, &providers, Some(&status));
        assert_eq!(
            by_block,
            [
                vec![&needing[0], &needing[6]],
                vec![&needing[3], &needing[6]],
                vec![&needing[4]],
            ]
        );
        assert_eq!(alone, [&needing[1], &needing[2], &needing[5]]);
        // Before the status is read a block of a maker shows no rows, so
        // its used-up window stands alone.
        let (by_block, alone) = needs_by_block(&blocks, &needing, &providers, None);
        assert!(by_block[2].is_empty());
        assert_eq!(alone, [&needing[1], &needing[2], &needing[4], &needing[5]]);
        // Before the providers are read nothing has a block.
        let (by_block, alone) = needs_by_block(&[], &needing, &Providers::default(), None);
        assert!(by_block.is_empty());
        assert_eq!(alone.len(), needing.len());

        // The cause line: each cause's words, by a middle dot; none, none.
        assert_eq!(
            cause_line(&[&needing[0]], &providers, &now),
            "Claude Code sign-in lost 2h ago \u{b7} crew shaper"
        );
        assert_eq!(
            cause_line(&[&needing[3], &needing[6]], &providers, &now),
            "5h used up until 14:21 \u{b7} opencode lists no models"
        );
        assert_eq!(cause_line(&[], &providers, &now), "");

        // A chip is lit by a cause about its own kind, never by a window.
        assert!(concerns(&needing[0], &providers.kinds[0]));
        assert!(!concerns(&needing[0], &providers.kinds[1]));
        assert!(concerns(&needing[6], &opencode));
        assert!(!concerns(&needing[3], &providers.kinds[1]));
    }

    /// A chip's words count the kind's groups and crew members that burn
    /// the row's provider: by its word for a block of a word, and those
    /// that name none for a block of a maker or of a harness alone; one
    /// group is one, crew is crew however many, and none is nothing. Both
    /// panes say how many models in place of the list, after the uses in the
    /// wide one, and nothing of models where the agent could not list them,
    /// whose words stand under the chip.
    #[test]
    fn a_chip_counts_the_groups_and_crew_that_burn_the_row_s_provider_by_its_kind() {
        let mut claude = kind("claude", "Claude Code", "Anthropic", true);
        claude.groups = (0..6)
            .map(|n| used(&format!("g{n}"), "", "claude"))
            .collect();
        claude.crew = (0..3)
            .map(|n| used(&format!("c{n}"), "", "claude"))
            .collect();
        let mut codex = kind("codex", "Codex", "OpenAI", true);
        codex.groups = vec![used("workers", "", "codex")];
        codex.crew = vec![used("lampman", "", "codex")];
        let mut opencode = kind("opencode", "opencode", "", true);
        opencode.groups = vec![
            used("a", "", "claude"),
            used("b", "", "codex"),
            used("c", "", "codex"),
            used("d", "", ""),
        ];
        let mut lone = kind("pi", "pi", "", true);
        lone.crew = vec![used("e", "", "")];
        let unused = kind("agy", "Antigravity", "Google", true);
        let providers = Providers {
            kinds: vec![claude, codex, opencode, lone, unused],
            providers: vec![maker("claude", "Anthropic"), maker("codex", "OpenAI")],
        };
        let shown: Vec<(&str, Vec<String>)> = blocks(&providers)
            .iter()
            .map(|block| {
                (
                    block.head(),
                    block
                        .kinds
                        .iter()
                        .map(|kind| uses_line(block, kind))
                        .collect(),
                )
            })
            .collect();
        let words = |list: &[&str]| list.iter().map(|w| w.to_string()).collect::<Vec<_>>();
        assert_eq!(
            shown,
            [
                ("Anthropic", words(&["6 groups, 3 crew", "1 group"])),
                ("OpenAI", words(&["1 group, 1 crew", "2 groups"])),
                ("opencode", words(&["1 group"])),
                ("pi", words(&["1 crew"])),
                ("Google", words(&[""])),
            ]
        );

        let mut listed = kind("claude", "Claude Code", "Anthropic", true);
        assert_eq!(models_count(&listed), "none listed");
        listed.models = vec!["opus".into()];
        assert_eq!(models_count(&listed), "1 model");
        listed.models = vec!["fable".into(), "opus".into(), "sonnet".into()];
        assert_eq!(models_count(&listed), "3 models");
        listed.models_unknown = "claude: not signed in".into();
        assert_eq!(models_count(&listed), "not listed");
        assert_eq!(counted(1, "group", "groups"), "1 group");
        assert_eq!(counted(9, "group", "groups"), "9 groups");

        let all = blocks(&providers);
        let (anthropic, google) = (&all[0], &all[4]);
        let mut claude = providers.kinds[0].clone();
        claude.models = vec!["fable".into(), "opus".into(), "sonnet".into()];
        assert_eq!(
            chip_words(anthropic, &claude),
            "6 groups, 3 crew \u{b7} 3 models"
        );
        let mut agy = providers.kinds[4].clone();
        agy.models = (0..14)
            .map(|n| format!("gemini-3-pro-preview-{n:04}"))
            .collect();
        assert_eq!(chip_words(google, &agy), "14 models");
        claude.models_unknown = "claude: not signed in".into();
        assert_eq!(chip_words(anthropic, &claude), "6 groups, 3 crew");
    }

    /// A row's line under the name is when the yard last told of the
    /// provider, and nothing where it has no answer: the kinds no source
    /// reads say so in the usage column alone.
    #[test]
    fn a_row_says_when_it_was_told_and_nothing_under_its_name_where_no_source_reads_it() {
        let now = noon();
        let agy = kind("agy", "Antigravity", "Google", true);
        let unread = Ledger {
            head: "Google",
            block: None,
            needs: Vec::new(),
            limits: Vec::new(),
            unread: vec![&agy],
            extras: Vec::new(),
            menu: None,
        };
        assert_eq!(unread.told(&now), "");
        let mut told = row("claude", "ambient");
        told.at = "2026-10-08T11:55:00Z".into();
        let read = Ledger {
            head: "Anthropic",
            block: None,
            needs: Vec::new(),
            limits: vec![&told],
            unread: Vec::new(),
            extras: Vec::new(),
            menu: None,
        };
        assert_eq!(read.told(&now), as_of_line(&told.at, &now));
        assert!(!read.told(&now).is_empty());
    }

    /// A login is named in words: the machine's own, a group's own key
    /// (whatever its hash), and a word the yard has no other name for as it
    /// came. No hash is shown.
    #[test]
    fn a_login_is_named_in_words_and_never_by_its_hash() {
        assert_eq!(login_words("ambient"), "this machine's login");
        assert_eq!(
            login_words("env:9b1e4f0c2a7d83e5f61b04c9d2e7a3f58c0b19d46e2f7a83c5d0e19b4f6a2c71"),
            "a group's own login"
        );
        assert_eq!(login_words("env:"), "a group's own login");
        assert_eq!(login_words("work"), "work");
        assert_eq!(login_words(""), "");
    }

    /// A row whose answers tell of no window says no limits are known; one
    /// with a window, or a failed read (which says "usage not read"), or no
    /// answer at all (which says what no source reads) does not. A window
    /// that would draw nothing counts as none.
    #[test]
    fn a_row_whose_answers_carry_no_window_says_no_limits_are_known() {
        let now = noon();
        let kimi = row("kimi", "ambient");
        assert!(no_limits_known(&[&kimi], &now));
        let mut blank = row("kimi", "ambient");
        blank.windows = vec![window("", None, "")];
        assert!(no_limits_known(&[&blank, &kimi], &now));
        let mut windowed = row("claude", "ambient");
        windowed.windows = vec![window("5h", Some(34.), "")];
        assert!(!no_limits_known(&[&windowed], &now));
        assert!(!no_limits_known(&[&kimi, &windowed], &now));
        let mut failed = row("codex", "ambient");
        failed.unknown = "exit status 1".into();
        assert!(!no_limits_known(&[&failed], &now));
        assert!(!no_limits_known(&[], &now));
    }
}
