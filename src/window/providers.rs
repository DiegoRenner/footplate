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
    Context, Div, Focusable, FontWeight, Rgba, SharedString, Stateful, Window, div, prelude::*, px,
    relative, rems,
};

use super::Footplate;
use super::chrome::row_shell;
use super::metrics::{RAIL_DOT, RAIL_LABEL, RAIL_TILE, ROW_LAMP};
use super::rail::RailTip;
use super::ui::shorten;
use crate::api::{
    LimitWindow, ProviderKind, ProviderLimits, ProviderStatus, ProviderUse, Providers,
};
use crate::model::{self, Model, Need};
use crate::select;
use crate::theme::{Palette, TYPE_BODY, TYPE_CODE, TYPE_LABEL, TYPE_META, TYPE_SECTION};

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

/// The assignments' columns, in rems: fixed, so that the cells of every row
/// stand under the head's. The model takes what is left of the table, which
/// is [`TABLE_MIN`] at the least: in a pane narrower than that, as the
/// window's floor leaves beside the list, the table scrolls sideways and no
/// column is crushed. The name's holds a group's name of [`NAME_CHARS`] at
/// the body size (`yardr-design-visual-designers`, 29), at about 7.5 pixels
/// a char as DejaVu Sans draws them, the widest face the window meets.
pub(crate) const NAME_WIDTH: f32 = 14.;
pub(crate) const PROVIDER_WIDTH: f32 = 5.;
pub(crate) const HARNESS_WIDTH: f32 = 5.5;
const TABLE_MIN: f32 = 34.5;

/// How many chars of a name its cell shows before an ellipsis
/// (`ui::shorten`): the cell never wraps, and the whole name is in its
/// tooltip.
const NAME_CHARS: usize = 29;

/// A kind's label column under a block's head, in rems, with the models
/// beside it: `Claude Code` at the label size, with room.
const KIND_WIDTH: f32 = 7.;

/// A usage window's row, in rems: its label (`weekly Fable`), the bar (at
/// most [`WINDOW_BAR_WIDTH`], at least [`WINDOW_BAR_MIN`] where the pane is
/// narrow), and the percent (`used up` at the most) after it; the reset
/// takes the rest, at the right.
const WINDOW_LABEL_WIDTH: f32 = 6.;
const WINDOW_BAR_WIDTH: f32 = 8.;
const WINDOW_BAR_MIN: f32 = 2.;
const WINDOW_PERCENT_WIDTH: f32 = 3.5;

/// The bar's height in pixels: a quiet measure, thinner than a line.
const WINDOW_BAR_HEIGHT: f32 = 4.;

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

/// What stands beside a kind's label: the models its agent lists, joined as
/// one line that wraps, or why it lists none, in the yard's words. The bool
/// says which: true for the models, which are typed as the yard's config has
/// them, false for the words.
pub(crate) fn models_line(kind: &ProviderKind) -> (String, bool) {
    match (kind.models_unknown.is_empty(), kind.models.is_empty()) {
        (false, _) => (format!("not listed ({})", kind.models_unknown), false),
        (true, true) => ("none listed".to_string(), false),
        (true, false) => (kind.models.join(", "), true),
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
    let words: Vec<&str> = match block.key {
        Key::Word(word) => vec![word],
        Key::Maker(_) | Key::Kind(_) => block
            .kinds
            .iter()
            .filter_map(|kind| status.kinds.iter().find(|row| row.kind == kind.kind))
            .map(|row| row.provider.as_str())
            .filter(|word| !word.is_empty())
            .collect(),
    };
    status
        .limits
        .iter()
        .filter(|row| words.contains(&row.provider.as_str()))
        .collect()
}

/// A kind's line where no source of the yard says its limits, so that its
/// block has no windows for it: not a thing that needs the person, and said
/// in the yard's own terms of what is missing.
pub(crate) fn no_usage_line(kind: &ProviderKind) -> String {
    format!(
        "no usage reported: no source of this yard reads {}'s limits",
        label(kind)
    )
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

/// One usage window as its row says it, in four parts: the label (with the
/// model after it where the window counts for one alone), how far it is used
/// as a whole percent where the provider says, whether it is used up, and
/// the reset's words.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct WindowRow {
    pub label: String,
    pub percent: Option<u32>,
    pub used_up: bool,
    /// `resets 14:30`, or `until 14:30` while it is used up; empty where
    /// the provider names no reset.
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
        (_, true) => String::new(),
        (true, false) => format!("until {reset}"),
        (false, false) => format!("resets {reset}"),
    };
    WindowRow {
        label: label.trim().to_string(),
        percent: used_percent(window),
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

/// What a cause says in its row of "Needs you". A kind that lists no models
/// has its label here and the yard's words for why on a line of its own.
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
            let told: Vec<String> = [who.clone(), ago(at, now)]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect();
            match told.is_empty() {
                true => format!("{name}: sign-in lost"),
                false => format!("{name}: sign-in lost ({})", told.join(", ")),
            }
        }
        Need::UsedUp {
            provider,
            window,
            model,
            resets_at,
        } => {
            let window = [*window, *model]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            let provider = provider_label(providers, provider);
            format!(
                "{provider} {window}: used up until {}",
                when(resets_at, now)
            )
        }
        Need::Paused { group, .. } => format!("group {group} is paused (limit 0)"),
        Need::ModelsUnknown(kind) => label(kind).to_string(),
    }
}

/// What names a cause among the rows of "Needs you", for the debug selectors
/// of the tests: a kind that lists no models by its kind, as the rows were
/// before the other causes, and each of the others by what it is about.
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
        Need::Paused { group, .. } => format!("paused {group}"),
        Need::ModelsUnknown(kind) => kind.kind.clone(),
    }
}

/// A line of small words in the faint colour, as the models under a kind
/// and what the yard says of its providers' answers are.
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

/// One provider's answer: its head line, then a row for each usage window,
/// or one quiet line where its read failed. The head line names it, says
/// its plan beside the name and, at the right in the meta type, when the
/// yard last told of it. `name` is what stands first on that line: the
/// block's head where the block has this answer alone, so that the block has
/// one head and not two, and the login it is of where the block has several
/// (the section head then names the provider). `at` is the answer's place
/// among the block's, which the debug selectors name it by.
fn limits_rows<Tz: TimeZone>(
    row: &ProviderLimits,
    name: Div,
    at: usize,
    now: &DateTime<Tz>,
    palette: Palette,
) -> Div
where
    Tz::Offset: Display,
{
    let word = row.provider.clone();
    let named = |what: &'static str| format!("providers {what} {word} {at}");
    let plan = row.plan.clone();
    let as_of = as_of_line(&row.at, now);
    let head = div()
        .debug_selector({
            let selector = named("head");
            move || selector.clone()
        })
        .flex()
        .items_baseline()
        .gap_2()
        .child(name)
        .children((!plan.is_empty()).then(|| {
            let selector = named("plan");
            div()
                .debug_selector(move || selector.clone())
                .text_size(rems(TYPE_BODY))
                .text_color(palette.faint)
                .child(plan)
        }))
        .child(div().flex_1())
        .children((!as_of.is_empty()).then(|| {
            let selector = named("as of");
            meta_line(as_of, palette)
                .flex_none()
                .debug_selector(move || selector.clone())
        }));
    let mut column = div()
        .debug_selector({
            let selector = named("limits");
            move || selector.clone()
        })
        .flex()
        .flex_col()
        .gap_1()
        .child(head);
    // A failed read: the person's words, and the source's whole behind the
    // pointer, as they came. They are not read for a cause.
    if !row.unknown.is_empty() {
        let selector = named("unknown");
        let words = row.unknown.clone();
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
    for (n, window) in row.windows.iter().enumerate() {
        let shown = window_row(window, now);
        if shown.label.is_empty() && shown.percent.is_none() && shown.reset.is_empty() {
            continue;
        }
        column = column.child(window_bar_row(
            &shown,
            format!("{} {n}", named("window")),
            palette,
        ));
    }
    column
}

/// A usage window drawn as a row: its label in a column of its own, a quiet
/// bar of its percent with the percent after it, and the reset at the right.
/// The bar's fill and words take the accent text while the window is used
/// up, which is something that needs the person; a window with no percent
/// has no bar.
fn window_bar_row(shown: &WindowRow, selector: String, palette: Palette) -> Div {
    let fill = match shown.used_up {
        true => palette.text_accent,
        false => palette.faint,
    };
    let bar_selector = format!("{selector} bar");
    // The bar gives way first where the pane is narrow, down to a stub.
    let bar = div()
        .flex_1()
        .min_w(rems(WINDOW_BAR_MIN))
        .max_w(rems(WINDOW_BAR_WIDTH))
        .children(shown.percent.or(shown.used_up.then_some(100)).map(|_| {
            div()
                .debug_selector(move || bar_selector.clone())
                .h(px(WINDOW_BAR_HEIGHT))
                .w_full()
                .rounded_full()
                .bg(palette.line)
                .child(
                    div()
                        .h_full()
                        .rounded_full()
                        .bg(fill)
                        .w(relative(shown.filled())),
                )
        }));
    // Where even that leaves the reset no room, as at the window's floor,
    // it wraps to a line of its own, still at the right.
    div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_2()
        .text_size(rems(TYPE_BODY))
        .child(
            div()
                .flex_none()
                .w(rems(WINDOW_LABEL_WIDTH))
                .child(shown.label.clone()),
        )
        .child(bar)
        .child(
            div()
                .flex_none()
                .w(rems(WINDOW_PERCENT_WIDTH))
                .when(shown.used_up, |el| el.text_color(palette.text_accent))
                .child(shown.amount()),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .justify_end()
                .whitespace_nowrap()
                .text_size(rems(TYPE_META))
                .text_color(match shown.used_up {
                    true => palette.text_accent,
                    false => palette.faint,
                })
                .child(shown.reset.clone()),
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
    /// Grants): a plain head with the entry's name, then what the yard last
    /// read of its providers as the entry shows it, as one column that
    /// scrolls. It starts at the window's top as a mode's pane does, its
    /// head in the title bar's strip: the column beside it has the band that
    /// keeps the traffic lights clear. It has no way back of its own: esc,
    /// the rail's item, the gear, a mode or a row shut the view; and no
    /// foot.
    pub(crate) fn talk_providers(
        &self,
        model: &Model,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        // The head holds only the entry's name.
        let head = div()
            .p_3()
            .border_b_1()
            .border_color(palette.line)
            .flex()
            .items_baseline()
            .child(
                div()
                    .debug_selector(|| "providers head".to_string())
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.providers_entry.name()),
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
            (ProvidersEntry::Providers, providers) => {
                self.providers_available(body, model, providers, palette, cx)
            }
            (ProvidersEntry::Assignments, Some(providers)) => {
                self.providers_assigned(body, providers, palette, cx)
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

    /// The "Providers" entry's rows: what needs the person where anything
    /// does, and from the read of `Providers`, once there is one, a block for
    /// each provider that a kind in use reaches and the kinds not in use on a
    /// line. A block's head is followed by the plan and usage windows the
    /// yard's status has for its provider, where it has any, and each kind
    /// that no source reads the limits of says so under its models.
    fn providers_available(
        &self,
        body: Stateful<Div>,
        model: &Model,
        providers: Option<&Providers>,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let section = |words: &str, color: Rgba| {
            div()
                .text_size(rems(TYPE_SECTION))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color)
                .child(words.to_string())
        };
        let now = chrono::Local::now();
        // The sections in the order they stand, each parted from the one
        // above by a hairline, as a window's sections are.
        let mut sections = Vec::new();
        let needing = model.providers_needing(&now.with_timezone(&Utc));
        if !needing.is_empty() {
            let none = Providers::default();
            let known = providers.unwrap_or(&none);
            let mut rows = div()
                .debug_selector(|| "providers needs".to_string())
                .flex()
                .flex_col()
                .gap_2()
                .child(section("Needs you", palette.text_accent));
            for need in &needing {
                let selector = format!("providers needs {}", need_key(need));
                // A kind that lists no models says why in the yard's words,
                // under its label; the other causes are one line.
                let because = match need {
                    Need::ModelsUnknown(kind) => Some(kind.models_unknown.clone()),
                    _ => None,
                };
                rows = rows.child(
                    div()
                        .debug_selector(move || selector.clone())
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
                                        .child(need_words(need, known, &now)),
                                )
                                .children(because.map(|words| {
                                    div()
                                        .text_size(rems(TYPE_META))
                                        .text_color(palette.text_accent)
                                        .child(words)
                                })),
                        ),
                );
            }
            sections.push(rows);
        }
        if let Some(providers) = providers {
            let status = model.provider_status();
            let mono = select::mono(cx);
            for block in blocks(providers) {
                let head = block.head().to_string();
                let limits: Vec<&ProviderLimits> = status
                    .iter()
                    .flat_map(|status| block_limits(&block, status))
                    .collect();
                let mut column = div()
                    .debug_selector({
                        let head = head.clone();
                        move || format!("providers block {head}")
                    })
                    .flex()
                    .flex_col()
                    .gap_2();
                // One head line: where the block has one provider's answer,
                // that answer's line is the block's head, with the plan and
                // when it was told beside the name; where it has several (two
                // logins of one word), the name heads the block and each
                // answer's line names its login.
                match &limits[..] {
                    [row] => {
                        column = column.child(limits_rows(
                            row,
                            section(&head, palette.text),
                            0,
                            &now,
                            palette,
                        ))
                    }
                    rows => {
                        column = column.child(section(&head, palette.text));
                        for (at, row) in rows.iter().enumerate() {
                            let login = meta_line(row.login.clone(), palette);
                            column = column.child(limits_rows(row, login, at, &now, palette));
                        }
                    }
                }
                for kind in &block.kinds {
                    column = column.child(self.kind_row(
                        kind,
                        !block.names(kind),
                        status.is_some_and(|status| unread_by_sources(status, kind)),
                        mono.as_ref(),
                        palette,
                    ));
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
        }
        body.children(sections.into_iter().enumerate().map(|(n, section)| {
            section.when(n > 0, |el| {
                el.pt_4().border_t_1().border_color(palette.line)
            })
        }))
    }

    /// One kind under a block's head, as a row: its label in a column of
    /// its own (left out where the head names it already) and beside it the
    /// models its agent lists, as one line that wraps, typed as the yard's
    /// config has them, or the yard's words for why there are none. A kind
    /// that no source reads the limits of says so under its models.
    fn kind_row(
        &self,
        kind: &ProviderKind,
        labelled: bool,
        unread: bool,
        mono: Option<&SharedString>,
        palette: Palette,
    ) -> Div {
        let (words, listed) = models_line(kind);
        let name = kind.kind.clone();
        let mut models = div()
            .debug_selector({
                let name = name.clone();
                move || format!("providers models {name}")
            })
            .text_color(palette.faint)
            .child(words);
        models = match (listed, mono) {
            (false, _) => models.text_size(rems(TYPE_META)),
            (true, Some(mono)) => models.text_size(rems(TYPE_CODE)).font_family(mono.clone()),
            (true, None) => models.text_size(rems(TYPE_CODE)),
        };
        let usage = unread.then(|| {
            meta_line(no_usage_line(kind), palette).debug_selector({
                let name = name.clone();
                move || format!("providers usage {name}")
            })
        });
        div()
            .debug_selector(move || format!("providers kind {name}"))
            .flex()
            .items_start()
            .gap_2()
            .when(labelled, |el| {
                let selector = format!("providers kind label {}", kind.kind);
                el.child(
                    div()
                        .debug_selector(move || selector)
                        .flex_none()
                        .w(rems(KIND_WIDTH))
                        .text_size(rems(TYPE_LABEL))
                        .font_weight(FontWeight::MEDIUM)
                        .child(label(kind).to_string()),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(models)
                    .children(usage),
            )
    }

    /// The "Assignments" entry from one read: the groups that run a harness
    /// kind, then the crew members, each part under its section head with
    /// the columns' names, and a part with no rows left out. Where none runs
    /// one, one quiet line.
    fn providers_assigned(
        &self,
        body: Stateful<Div>,
        providers: &Providers,
        palette: Palette,
        cx: &mut Context<Self>,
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
        let parts = [("Groups", "groups", groups), ("Crew", "crew", crew)];
        body.children(
            parts
                .into_iter()
                .filter(|(_, _, rows)| !rows.is_empty())
                .enumerate()
                .map(|(n, (words, key, rows))| {
                    assigned_part(words, key, rows, providers, mono.as_ref(), palette)
                        .when(n > 0, |el| {
                            el.pt_4().border_t_1().border_color(palette.line)
                        })
                }),
        )
    }
}

/// One part of the assignments: its section head, then a table of its rows
/// under the columns' names. The table keeps [`TABLE_MIN`] and scrolls
/// sideways in a pane narrower than that.
fn assigned_part(
    words: &'static str,
    key: &'static str,
    rows: Vec<Use<'_>>,
    providers: &Providers,
    mono: Option<&SharedString>,
    palette: Palette,
) -> Div {
    // A cell of a fixed width, so that the columns line up down the rows
    // and under the head's words.
    let cell = |width: f32| div().flex_none().w(rems(width));
    let head = div()
        .debug_selector(move || format!("providers assignments head {key}"))
        .flex()
        .items_baseline()
        .gap_2()
        .text_size(rems(TYPE_META))
        .text_color(palette.faint)
        .child(cell(NAME_WIDTH).child("Name"))
        .child(cell(PROVIDER_WIDTH).child("Provider"))
        .child(cell(HARNESS_WIDTH).child("Harness"))
        .child(div().flex_1().min_w_0().child("Model"));
    let mut table = div().flex().flex_col().gap_1().child(head);
    for used in rows {
        let selector = format!("providers assignment {} {}", used.kind.kind, used.name);
        let model_selector = format!("{selector} model");
        let name_selector = format!("{selector} name");
        let default = used.model.is_empty();
        let mut model_words = div()
            .debug_selector(move || model_selector.clone())
            .text_color(palette.faint)
            .child(used.model_words().to_string());
        // A model is typed as the yard's config has it: the code role.
        // The harness's default is words, in the meta.
        model_words = match (default, mono) {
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
        // The name never wraps: past what the cell holds it ends in an
        // ellipsis, and the whole name is under the pointer.
        let whole = used.name.to_string();
        let name = cell(NAME_WIDTH)
            .id(SharedString::from(name_selector.clone()))
            .debug_selector(move || name_selector.clone())
            .text_size(rems(TYPE_BODY))
            .whitespace_nowrap()
            .overflow_hidden()
            .child(shorten(used.name, NAME_CHARS))
            .tooltip(move |_, cx| cx.new(|_| RailTip(whole.clone())).into());
        table = table.child(
            div()
                .debug_selector(move || selector.clone())
                .flex()
                .items_baseline()
                .gap_2()
                .child(name)
                .child(provider)
                .child(
                    cell(HARNESS_WIDTH)
                        .text_size(rems(TYPE_BODY))
                        .child(label(used.kind).to_string()),
                )
                .child(model_words.flex_1().min_w_0()),
        );
    }
    let section = div()
        .text_size(rems(TYPE_SECTION))
        .font_weight(FontWeight::SEMIBOLD)
        .child(words);
    div()
        .debug_selector(move || format!("providers assignments {key}"))
        .flex()
        .flex_col()
        .gap_2()
        .child(section)
        .child(
            div()
                .id(SharedString::from(format!("providers table {key}")))
                .flex()
                .flex_none()
                .overflow_x_scroll()
                .child(table.flex_1().min_w(rems(TABLE_MIN))),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{LimitsKind, ProviderName};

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
            ("fable, opus, sonnet".to_string(), true)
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
            "no usage reported: no source of this yard reads Codex's limits"
        );
        // A yard that sent no label is named by the kind.
        assert_eq!(
            no_usage_line(&kind("agy", "", "", true)),
            "no usage reported: no source of this yard reads agy's limits"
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
                row("5h", "46%", "resets 14:30"),
                row("weekly Fable", "38%", "resets 9 Oct 09:30"),
                row("weekly", "76%", "resets 9 Oct 09:30"),
                row("weekly", "61%", "resets 4 Dec 01:27"),
                row("5h", "used up", "until 14:30"),
                row("weekly Fable", "used up", "until 9 Oct 09:30"),
                row("5h", "100%", "resets 09:30"),
                row("5h", "120%", "resets Yesterday 09:30"),
                row("5h", "46%", "resets 14:30"),
                row("5h", "47%", "resets 14:30"),
                row("5h", "99%", "resets 14:30"),
                row("5h", "", "resets 14:30"),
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
            "resets 15:00"
        );

        // When the yard last told: how long ago, for a quiet provider as for
        // a busy one, and nothing for a time it cannot read.
        assert_eq!(as_of_line("2026-10-08T11:55:00Z", &now), "as of 5m ago");
        assert_eq!(as_of_line("2026-10-08T11:59:40Z", &now), "as of now");
        assert_eq!(as_of_line("2026-10-08T07:00:00Z", &now), "as of 5h ago");
        assert_eq!(as_of_line("2026-10-05T12:00:00Z", &now), "as of 3d ago");
        assert_eq!(as_of_line("", &now), "");
        assert_eq!(as_of_line("long ago", &now), "");
    }

    /// Each cause of "Needs you" is a row in its own words: a sign-in lost
    /// by the kind's label with whose session it was and how long ago, a
    /// window used up by its provider's maker and until when, a group paused
    /// by its limit, and a kind that lists no models by its label alone, its
    /// words being a line of their own.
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
            "Codex: sign-in lost (group reviewers, 2h ago)"
        );
        assert_eq!(
            words(signed_out("codex", "crew yardmaster")),
            "Codex: sign-in lost (crew yardmaster, 2h ago)"
        );
        // A kind the read of the providers has not (or not yet) stands by
        // its word, and a session the yard names neither for says no more.
        assert_eq!(words(signed_out("kimi", "")), "kimi: sign-in lost (2h ago)");
        assert_eq!(
            words(Need::SignedOut {
                kind: "codex",
                at: "",
                who: String::new()
            }),
            "Codex: sign-in lost"
        );
        let used_up =
            |provider: &'static str, window: &'static str, model: &'static str| Need::UsedUp {
                provider,
                window,
                model,
                resets_at: "2026-10-09T09:30:00Z",
            };
        assert_eq!(
            words(used_up("claude", "5h", "")),
            "Anthropic 5h: used up until 9 Oct 09:30"
        );
        assert_eq!(
            words(used_up("claude", "weekly", "Fable")),
            "Anthropic weekly Fable: used up until 9 Oct 09:30"
        );
        // The provider's word as it comes where the table names no maker.
        assert_eq!(
            words(used_up("moonshot", "5h", "")),
            "moonshot 5h: used up until 9 Oct 09:30"
        );
        assert_eq!(
            words(Need::Paused {
                group: "reviewers",
                kind: "codex"
            }),
            "group reviewers is paused (limit 0)"
        );
        let silent = kind("opencode", "opencode", "", true);
        assert_eq!(words(Need::ModelsUnknown(&silent)), "opencode");

        // The rows are keyed by what they are about: the old rows by their
        // kind, as before.
        assert_eq!(need_key(&Need::ModelsUnknown(&silent)), "opencode");
        assert_eq!(need_key(&signed_out("codex", "")), "signed out codex");
        assert_eq!(need_key(&used_up("claude", "5h", "")), "used up claude 5h");
        assert_eq!(
            need_key(&used_up("claude", "weekly", "Fable")),
            "used up claude weekly Fable"
        );
        assert_eq!(
            need_key(&Need::Paused {
                group: "reviewers",
                kind: "codex"
            }),
            "paused reviewers"
        );
    }
}
