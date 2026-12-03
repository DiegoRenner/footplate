//! The rail's Agents item and the view it opens: the yard's providers, its
//! agent groups and its default routes, each read as full-width bands, one
//! under another, in a list column of three entries and the chosen entry's
//! pane beside it, as Decide's panes stand beside its list. The item is a
//! word at the rail's foot with one mark, a dot where something needs the
//! person. The view changes nothing itself: it is configuration, like the
//! settings, and stands where they do as a sheet, not as a mode of work.
//!
//! "Providers" is the page of [`super::providers`]; "Agent groups" and
//! "Routing" are this module's. A band is [`piece_band`]: the piece's name,
//! its fields each read as a small caption over its value, and at its right
//! end, empty here, the room a later bead puts its ⋯ and Edit in. "Agent
//! groups" has one band for each group the yard's `Groups` call answers that
//! an agent runs in (runner `herdr`), in the store's order, then a short
//! "Crew" section from `Providers`. "Routing" has the yard defaults of
//! `Routes` (the routes with no depot) that name an agent group, by stage in
//! the order `Flows` serves its stages: the stages are rows under the entry
//! in the list column, and the page is the one picked, each route a band
//! whose links are read top to bottom. A link whose group is paused, or
//! whose provider is used up, says so. The rules are plain functions of the
//! reads, tested with no screen.

use std::fmt::Display;

use chrono::{DateTime, TimeZone, Utc};
use gpui::{
    AnyElement, App, ClipboardItem, Context, Corner, Div, Focusable, FontWeight, MouseDownEvent,
    SharedString, Stateful, Window, anchored, canvas, deferred, div, font, prelude::*, px, rems,
};

use super::Footplate;
use super::build::paint_notch;
use super::chrome::row_shell;
use super::metrics::{
    BUILD_NOTCH_HIGH, BUILD_NOTCH_WIDE, RADIUS_CARD, RADIUS_CONTROL, RAIL_DOT, RAIL_LABEL,
    RAIL_TILE, ROW_LAMP, ledger_fits,
};
use super::providers::{
    ASKING, DEFAULT_MODEL, LAMP_GAP, Lamp, LampCounts, Next, PANE_HEAD, PageActs, Use, blocks,
    counted, crew, kind_fix, label, lamp, meta_line, pill, providers_available, quiet, when,
};
use super::rail::RailTip;
use super::ui::{shorten, small_button};
use crate::api::{FlowDepot, Group, ProviderKind, ProviderStatus, Providers, Route, WAIT};
use crate::model::{self, Model, Need, StepCard};
use crate::select;
use crate::theme::{Palette, TYPE_BODY, TYPE_CODE, TYPE_LABEL, TYPE_META, TYPE_TITLE, mix};

/// What a group's prompt says where it names none.
const NO_PROMPT: &str = "none";

/// What the Agent groups entry says of a yard with no agent group.
const NO_GROUPS: &str = "This yard has no agent groups yet";

/// What the Routing entry says of a yard with no default route.
const NO_ROUTES: &str = "This yard has no default routes yet";

/// The heading over the crew members, who run a harness and are no group's.
const CREW: &str = "Crew";

/// The runner of a group whose sessions an agent runs in: the groups the
/// Agent groups entry lists. A script's (`exec`), a person's (`manual`) and
/// a peer's are not listed there.
pub(crate) const AGENT_RUNNER: &str = "herdr";

/// What the routing page says after its stage's count of routes, once:
/// how a route is read.
const READ_WORDS: &str = "each read top to bottom: the first link that holds takes the bead";

/// The chars a route's name, its filters in the yard's words, shows before
/// an ellipsis; the whole is under the pointer. A group's name is never cut:
/// its column is as wide as the longest needs ([`name_width`]).
const FILTERS_CHARS: usize = 120;

/// The gap between a band's cells, in pixels: 2 below the design's 14 to
/// keep the longest group name whole at the comparison window's width.
const BAND_GAP: f32 = 12.;

/// A field's caption over its value, in rems: the design's 11 pixels, a
/// step under the meta size, so that it is read as the value's label. The
/// lines of a band's text are the design's too, in rems (14 for a caption,
/// 17 for a value, 18 for a name): gpui's own is taller, and a band of two
/// lines would stand higher than the design's.
const CAPTION: f32 = 11. / 16.;
const CAPTION_LINE: f32 = 14. / 16.;
const VALUE_LINE: f32 = 17. / 16.;
const NAME_LINE: f32 = 18. / 16.;

/// The room at a band's right end, in rems: an agent group's ⋯ and its
/// switch with the gap between them (the frame's 28, 10 and 30). A band
/// that has neither (a crew member's) keeps it empty, so that its columns
/// stand where a group's do.
const BAND_END: f32 = (DOTS + END_GAP + SWITCH_WIDE) / 16.;

/// A band's ⋯, square, in pixels, and the gap between it and the switch.
pub(crate) const DOTS: f32 = 28.;
const END_GAP: f32 = 10.;

/// A band's switch, in pixels: its track, its knob and the room round the
/// knob (the frame's 30 by 18, 14 and 2).
pub(crate) const SWITCH_WIDE: f32 = 30.;
pub(crate) const SWITCH_HIGH: f32 = 18.;
const KNOB: f32 = 14.;
const KNOB_ROOM: f32 = 2.;

/// A group's band, in pixels: its face at least this high inside its edge,
/// with this much above and under its line, and the gap between two bands
/// (look.md's 48 high with 6 between).
const GROUP_FACE: f32 = 46.;
const GROUP_PAD: f32 = 0.;
const BANDS_GAP: f32 = 6.;

/// The least name column of the Agent groups page, in rems: the frame's
/// lamp and name cells (26 and 196 pixels) less the 4 pixels more of left
/// padding than the frame's band has and the 12 of the gap after the
/// column, so that its columns stand where the frame's do while the band
/// has the room.
const GROUP_NAMES: f32 = (26. + 196. - 16.) / 16.;

/// The popover a refused pull opens at the switch, and the menu of a ⋯, in
/// pixels: the popover's width, and how far under its control each hangs,
/// clear of the notch.
pub(crate) const WHY_WIDE: f32 = 290.;
const HANG: f32 = 10.;

/// The key hint bar at the page's foot, in pixels (look.md's 32).
const FOOT_HIGH: f32 = 32.;

/// A route's band, in pixels: its head at least this high, with this much
/// above and under it (the design's 34 and 3).
const ROUTE_FACE: f32 = 34.;
const ROUTE_PAD: f32 = 3.;

/// The columns of a band's fields, in order, each by the label that names
/// it: its width in rems and the chars its value shows before an ellipsis.
/// Every value is typed as the yard has it, in the code face at one size, so
/// that the values of a band stand on one baseline. The widths are the
/// page's, the same for every band, sized to leave the longest group name
/// its room at the 1200 window; a longer field value keeps its whole under
/// the pointer.
const COLUMNS: [(&str, f32, usize); 3] = [
    ("Harness", 5.75, 12),
    ("Model", 13.25, 28),
    ("Prompt", 7.5, 16),
];

/// A manual group's members stand over the model's and the prompt's
/// columns, which a manual group has none of.
const MEMBERS: &str = "Members";

/// A field's label and display value, with the whole value where the words
/// shown are only its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Field {
    label: &'static str,
    value: String,
    /// The full text behind a shortened display value, such as a prompt's
    /// file name and the path it came from.
    tooltip: Option<String>,
}

impl Field {
    fn new(label: &'static str, value: impl Into<String>) -> Field {
        Field {
            label,
            value: value.into(),
            tooltip: None,
        }
    }
}

/// A route's ladder: the width of the word that says which link a row is
/// (`first`, `else`), and of the group's name, in rems (the design's 44 and
/// 210).
const RUNG_KIND: f32 = 2.75;
const RUNG_GROUP: f32 = 13.125;

/// The view's three entries: the providers, the groups and the routes. Which
/// one shows is the window's, kept while it runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum AgentsEntry {
    /// The providers: what needs the person first, then each provider a
    /// group or crew member burns, and the kinds not in use.
    #[default]
    Providers,
    /// The agent groups of the yard, each with its harness, model, prompt
    /// and how many sessions it runs at once, then the crew members.
    Groups,
    /// The routes of the yard's own, which every depot without its own
    /// follows: one stage at a time, each a filter and a chain of groups.
    Routing,
}

impl AgentsEntry {
    /// The entries in the order the list has them.
    pub const ALL: [AgentsEntry; 3] = [
        AgentsEntry::Providers,
        AgentsEntry::Groups,
        AgentsEntry::Routing,
    ];

    /// The entry's name, as its row and its pane's head say it.
    pub fn name(self) -> &'static str {
        match self {
            AgentsEntry::Providers => "Providers",
            AgentsEntry::Groups => "Agent groups",
            AgentsEntry::Routing => "Routing",
        }
    }

    /// The word the debug selectors of the entry's row stand under.
    fn key(self) -> &'static str {
        match self {
            AgentsEntry::Providers => "providers",
            AgentsEntry::Groups => "groups",
            AgentsEntry::Routing => "routing",
        }
    }

    /// The entry a step forward goes to: the next in the list's order, round
    /// the ends.
    pub fn next(self) -> AgentsEntry {
        match self {
            AgentsEntry::Providers => AgentsEntry::Groups,
            AgentsEntry::Groups => AgentsEntry::Routing,
            AgentsEntry::Routing => AgentsEntry::Providers,
        }
    }

    /// The entry a step back goes to: the one before, round the ends.
    pub fn previous(self) -> AgentsEntry {
        match self {
            AgentsEntry::Providers => AgentsEntry::Routing,
            AgentsEntry::Groups => AgentsEntry::Providers,
            AgentsEntry::Routing => AgentsEntry::Groups,
        }
    }
}

/// What the item says under the pointer: its name, and how many kinds need
/// the person where any do; where the yard is away, that, as the modes'
/// tiles say it.
pub(crate) fn tip(live: bool, needing: usize) -> String {
    match (live, needing) {
        (false, _) => "the yard is away".to_string(),
        (true, 0) => "Agents".to_string(),
        (true, 1) => "Agents: 1 needs you".to_string(),
        (true, n) => format!("Agents: {n} need you"),
    }
}

/// Whether the item carries its dot: a kind needs the person and the yard
/// can be asked. What was read of a yard that is away says nothing of it.
/// The view's "Providers" entry carries the same dot, for the same reason.
pub(crate) fn marked(live: bool, needing: usize) -> bool {
    live && needing > 0
}

/// Whether a page's quiet line says the yard is asked: while a read is out,
/// and before any read where no notice says why there are no rows.
pub(crate) fn asking(out: bool, read: bool, notice: bool) -> bool {
    out || (!read && !notice)
}

/// The line under the Providers entry's name: how many providers are in
/// use and how many things need the person.
pub(crate) fn providers_count(in_use: usize, needing: usize) -> String {
    let used = match in_use {
        0 => "none in use".to_string(),
        n => format!("{n} in use"),
    };
    match needing {
        0 => used,
        1 => format!("{used} \u{b7} 1 needs you"),
        n => format!("{used} \u{b7} {n} need you"),
    }
}

/// The line under the Agent groups entry's name: how many groups, and how
/// many of them are paused.
pub(crate) fn groups_count(groups: usize, paused: usize) -> String {
    match (groups, paused) {
        (0, _) => "none".to_string(),
        (n, 0) => counted(n, "group", "groups"),
        (n, p) => format!("{} \u{b7} {p} paused", counted(n, "group", "groups")),
    }
}

/// The line under the Routing entry's name, and the one pill of its head:
/// the yard's own routes, the ones every depot without its own follows.
pub(crate) fn routes_count(routes: usize) -> String {
    match routes {
        0 => "the yard default \u{b7} none".to_string(),
        n => format!("the yard default \u{b7} {}", counted(n, "route", "routes")),
    }
}

/// Whether a group is paused. An agent group is paused by its limit of 0
/// alone, as the yard counts it: a switch's pause sets the limit and
/// remembers nothing, and the status, read after the groups, says the same
/// of it a moment later. Another group is paused where its limit is 0 and
/// the yard remembers the limit it was paused from (`yardr provider off`),
/// or the status names it.
pub(crate) fn group_paused(group: &Group, status: Option<&ProviderStatus>) -> bool {
    match agent_group(group) {
        true => group.limit == 0,
        false => {
            (group.limit == 0 && group.paused_limit.is_some())
                || status.is_some_and(|status| status.paused.iter().any(|p| p.group == group.name))
        }
    }
}

/// Whether a group's switch stands on: where the window pulled it and the
/// yard has not answered, as it was pulled; else as the group was read.
pub(crate) fn switch_on(
    group: &Group,
    status: Option<&ProviderStatus>,
    pulled: Option<&(String, bool)>,
) -> bool {
    match pulled {
        Some((name, on)) if *name == group.name => *on,
        _ => !group_paused(group, status),
    }
}

/// What a group's switch says under the pointer: how many of its sessions
/// run at once, or, paused, how many will once it is pulled on.
pub(crate) fn switch_tip(group: &Group) -> String {
    match group.limit {
        0 => format!(
            "paused \u{b7} {} at once when on",
            group.paused_limit.filter(|limit| *limit > 0).unwrap_or(1)
        ),
        n => format!("{n} at once"),
    }
}

/// What the popover of a refused pull says first: where the group went back
/// to, as it was read.
pub(crate) fn went_back(name: &str, on: bool) -> String {
    match on {
        true => format!("{name} went back to running"),
        false => format!("{name} went back to paused"),
    }
}

/// The command the menu's Copy command puts on the clipboard. The name is
/// the yard's text and the command is pasted into a shell, so a name with
/// anything but letters, digits and `._-` is single-quoted (and one that
/// begins with `-` is, so it is never taken as a flag).
pub(crate) fn group_command(name: &str) -> String {
    let plain = !name.is_empty()
        && !name.starts_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if plain {
        format!("yardr group show {name}")
    } else {
        format!("yardr group show '{}'", name.replace('\'', "'\\''"))
    }
}

/// The harness kind a group runs: the one its config names, or the one
/// `Providers` lists it under (the yard's default).
fn group_kind<'a>(group: &Group, providers: &'a Providers) -> Option<&'a ProviderKind> {
    providers
        .kinds
        .iter()
        .find(|kind| match group.config.kind.as_str() {
            "" => kind.groups.iter().any(|used| used.name == group.name),
            named => kind.kind == named,
        })
}

/// The fix a refused pull's popover offers: the step its harness kind needs
/// first where that is a sign-in or an install, as the kind's Providers band
/// offers it (with the open card that stands for it), and the words of its
/// button (`Sign in to Kimi…`). None where the kind needs neither, or is not
/// known.
pub(crate) fn group_fix(
    group: &Group,
    providers: Option<&Providers>,
    needing: &[Need],
    status: Option<&ProviderStatus>,
    cards: &[StepCard],
) -> Option<(String, Next, String)> {
    kind_fix(group_kind(group, providers?)?, needing, status, cards)
}

/// The stage Show its routes opens Routing at: that of the first route
/// whose links name the group, in the order the page lists them; the first
/// stage where none does.
pub(crate) fn routes_stage<'a>(stages: &[(&'a str, Vec<&Route>)], group: &str) -> Option<&'a str> {
    routes_stage_any(stages, &[group])
}

/// The stage a provider's Show its routes opens Routing at: that of the
/// first route whose links name any of `groups`, its groups; the first
/// stage where none does.
pub(crate) fn routes_stage_any<'a>(
    stages: &[(&'a str, Vec<&Route>)],
    groups: &[&str],
) -> Option<&'a str> {
    stages
        .iter()
        .find(|(_, routes)| {
            routes
                .iter()
                .any(|route| route.links().any(|(name, _)| groups.contains(&name)))
        })
        .or(stages.first())
        .map(|(stage, _)| *stage)
}

/// Where a step of the keys goes from the band `at` of the bands `names`,
/// `by` one way or the other: the next or the previous band; the first (or
/// the last) where none is walked to; and none past either end, where the
/// step goes on to the next or the previous entry of the view, so that the
/// keys walk every band and still reach the other entries.
pub(crate) fn walk<'a>(names: &[&'a str], at: Option<&str>, by: isize) -> Option<&'a str> {
    let next = match names.iter().position(|name| Some(*name) == at) {
        Some(place) => place as isize + by,
        None if by < 0 => names.len() as isize - 1,
        None => 0,
    };
    usize::try_from(next)
        .ok()
        .and_then(|next| names.get(next).copied())
}

/// The menu's two items, each with its key (look.md: a key written ⌘ on
/// macOS reads Ctrl elsewhere).
pub(crate) fn menu_items() -> [(&'static str, &'static str, String); 2] {
    let copy = match cfg!(target_os = "macos") {
        true => "\u{2318}C".to_string(),
        false => "Ctrl+C".to_string(),
    };
    [
        ("routes", "Show its routes", "R".to_string()),
        ("copy", "Copy command", copy),
    ]
}

/// A group's harness as its band says it: the label of the kind a herdr
/// group runs (the kind it names, or, where it names none, the one `Providers`
/// lists it under, the yard's default), and the runner where it is not a herdr
/// group or the kind is not known.
pub(crate) fn harness_words(group: &Group, providers: Option<&Providers>) -> String {
    let kind = match (group.runner.as_str(), group.config.kind.as_str()) {
        ("herdr", "") => providers.and_then(|providers| {
            providers
                .kinds
                .iter()
                .find(|kind| kind.groups.iter().any(|used| used.name == group.name))
                .map(|kind| kind.kind.as_str())
        }),
        ("herdr", kind) => Some(kind),
        _ => None,
    };
    match kind {
        Some(kind) => providers
            .and_then(|providers| providers.kinds.iter().find(|known| known.kind == kind))
            .map_or(kind, label)
            .to_string(),
        None => group.runner.clone(),
    }
}

/// The file a prompt is read from as its band names it: the config's path
/// by its last part (`roles/builder.md` is `builder.md`), and none where the
/// group names no prompt.
pub(crate) fn prompt_words(path: &str) -> String {
    match path.rsplit(['/', '\\']).next().unwrap_or_default() {
        "" => NO_PROMPT.to_string(),
        name => name.to_string(),
    }
}

/// A group's fields as its band reads them, each a label and the value under
/// it: the harness; a herdr group's model and prompt, a manual group's
/// members. A script or a peer has its runner alone. How many sessions it
/// runs at once is its switch's tooltip, and whose login it runs on is its
/// edit's to show, not the band's.
pub(crate) fn group_fields(group: &Group, providers: Option<&Providers>) -> Vec<Field> {
    let herdr = group.runner == "herdr";
    let mut fields = vec![Field::new("Harness", harness_words(group, providers))];
    if herdr {
        fields.push(Field::new(
            "Model",
            match group.config.model.is_empty() {
                true => DEFAULT_MODEL.to_string(),
                false => group.config.model.clone(),
            },
        ));
        fields.push(Field {
            label: "Prompt",
            value: prompt_words(&group.config.prompt),
            tooltip: (!group.config.prompt.is_empty()).then(|| group.config.prompt.clone()),
        });
    } else if !group.members.is_empty() {
        fields.push(Field::new("Members", group.members.join(", ")));
    }
    fields
}

/// Whether a group is one an agent runs in, which the Agent groups entry
/// lists and counts.
pub(crate) fn agent_group(group: &Group) -> bool {
    group.runner == AGENT_RUNNER
}

/// Whether a route is one the Routing entry lists: a link of it names an
/// agent group. A name the yard's groups do not have, or groups not read
/// yet, count as an agent's, so that a route is left out only where every
/// group it names is known to be a script's, a person's or a peer's.
pub(crate) fn agent_route(route: &Route, groups: &[Group]) -> bool {
    route.links().any(|(name, _)| {
        name != WAIT
            && groups
                .iter()
                .find(|group| group.name == name)
                .is_none_or(agent_group)
    })
}

/// A crew member's fields: its harness and the model it asks for.
fn crew_fields(used: &Use<'_>) -> Vec<Field> {
    vec![
        Field::new("Harness", label(used.kind)),
        Field::new("Model", used.model_words()),
    ]
}

/// The stages of the flows the yard serves, each once, in the order of their
/// first place: the depots in the served order, each flow's stages in travel
/// order.
pub(crate) fn stage_order(depots: &[FlowDepot]) -> Vec<&str> {
    let mut order: Vec<&str> = Vec::new();
    for stage in depots
        .iter()
        .flat_map(|depot| &depot.flows)
        .flat_map(|flow| &flow.stages)
    {
        if !order.contains(&stage.stage.as_str()) {
            order.push(&stage.stage);
        }
    }
    order
}

/// The yard defaults among `routes` (those with no depot) by stage: the
/// stages `order` names first, in that order, then those it does not, by
/// name; and each stage's routes in the order the yard tries them, which is
/// the order it answers them in.
pub(crate) fn by_stage<'a>(
    routes: impl IntoIterator<Item = &'a Route>,
    order: &[&str],
) -> Vec<(&'a str, Vec<&'a Route>)> {
    let mut stages: Vec<(&str, Vec<&Route>)> = Vec::new();
    for route in routes.into_iter().filter(|route| route.is_default()) {
        match stages.iter_mut().find(|(stage, _)| *stage == route.stage) {
            Some((_, rows)) => rows.push(route),
            None => stages.push((&route.stage, vec![route])),
        }
    }
    let place = |stage: &str| order.iter().position(|known| *known == stage);
    stages.sort_by(|(a, _), (b, _)| match (place(a), place(b)) {
        (Some(a), Some(b)) => a.cmp(&b),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.cmp(b),
    });
    stages
}

/// The routes the Routing entry lists, by stage ([`by_stage`]): the yard's
/// defaults that name an agent group ([`agent_route`]).
pub(crate) fn routed(model: &Model) -> Vec<(&str, Vec<&Route>)> {
    let groups = model.groups().unwrap_or_default();
    by_stage(
        (model.routes().unwrap_or_default())
            .iter()
            .filter(|route| agent_route(route, groups)),
        &stage_order(model.depots()),
    )
}

/// The stage the Routing entry shows: the one picked, where the routes
/// still have it, else the first they have; none where they have none.
pub(crate) fn shown_stage<'a>(
    stages: &[(&'a str, Vec<&Route>)],
    picked: Option<&str>,
) -> Option<&'a str> {
    stages
        .iter()
        .find(|(stage, _)| Some(*stage) == picked)
        .or(stages.first())
        .map(|(stage, _)| *stage)
}

/// How many of `groups` an agent runs in, and how many of those are paused:
/// what the Agent groups entry and its head count.
pub(crate) fn agent_counts(groups: &[Group], status: Option<&ProviderStatus>) -> (usize, usize) {
    let agents: Vec<&Group> = groups.iter().filter(|group| agent_group(group)).collect();
    let paused = agents
        .iter()
        .filter(|group| group_paused(group, status))
        .count();
    (agents.len(), paused)
}

/// The line over a stage's routes: its count, and how each is read.
pub(crate) fn stage_words(routes: usize) -> String {
    format!("{} \u{b7} {READ_WORDS}", counted(routes, "route", "routes"))
}

/// What a route takes, in the yard's words (`yardr route list`'s and
/// `group show`'s): the bead type, the labels, the priorities, whose beads,
/// each as the route sets it and joined by a middle dot; "any bead" where it
/// sets none. A route that names no originator takes the operator's beads
/// alone, which is the yard's rule for every route and so is not said; one
/// that takes `any` originator says nothing of it either, since every bead
/// it could see is one.
pub(crate) fn filters_words(route: &Route) -> String {
    let mut parts = Vec::new();
    if let Some(bead_type) = route.bead_type.as_deref().filter(|word| !word.is_empty()) {
        parts.push(format!("type {bead_type}"));
    }
    let labels: Vec<&str> = route
        .label
        .iter()
        .chain(&route.and_labels)
        .map(String::as_str)
        .filter(|label| !label.is_empty())
        .collect();
    match labels.as_slice() {
        [] => {}
        [one] => parts.push(format!("label {one}")),
        many => parts.push(format!("labels {}", many.join(", "))),
    }
    match route.bead_priority {
        Some(0) => parts.push("beads P0".to_string()),
        Some(urgent) => parts.push(format!("beads P0-P{urgent}")),
        None => {}
    }
    if let Some(who) = (route.originator.as_deref()).filter(|who| !who.is_empty() && *who != "any")
    {
        parts.push(format!("originator {who}"));
    }
    match parts.is_empty() {
        true => "any bead".to_string(),
        false => parts.join(" \u{b7} "),
    }
}

/// One row of a route's ladder: which link it is, and the group and the
/// condition it is taken under as typed.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Rung<'a> {
    /// `first` or `else`.
    pub kind: &'static str,
    pub group: &'a str,
    /// The condition as typed; empty where the link always holds.
    pub when: &'a str,
}

/// A route's ladder, top to bottom: the first group and each group tried
/// after it. The chain ends at a `wait` link where the route has one, and
/// links after it are never tried, so they are not drawn; nor is the wait
/// itself, which is what the yard does where no link holds, as the page's
/// head line says.
pub(crate) fn ladder(route: &Route) -> Vec<Rung<'_>> {
    route
        .links()
        .take_while(|(group, _)| *group != WAIT)
        .enumerate()
        .map(|(at, (group, when))| Rung {
            kind: if at == 0 { "first" } else { "else" },
            group,
            when,
        })
        .collect()
}

/// What the yard does with a link of a ladder as it stands now.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum LinkState {
    /// Nothing says the link is passed over.
    Open,
    /// The group is paused: it takes no bead, and the chain goes on.
    Paused,
    /// The provider the group burns has a window used up until the time
    /// (empty where the yard gives none).
    UsedUp(String),
}

impl LinkState {
    /// The words the link says of itself, in the Providers page's own.
    pub fn words(&self) -> Option<String> {
        match self {
            LinkState::Open => None,
            LinkState::Paused => Some("paused \u{b7} skipped".to_string()),
            LinkState::UsedUp(until) if until.is_empty() => Some("used up".to_string()),
            LinkState::UsedUp(until) => Some(format!("used up until {until}")),
        }
    }
}

/// What stands of the group a link names: paused, or its provider used up,
/// or neither. The provider is the one the group's own uses burn (`Providers`
/// lists each group under its kind with the provider word it burns), and a
/// window of it counts where it counts for every model or for the group's
/// own. A group the yard has no record of says nothing.
pub(crate) fn link_state<Tz: TimeZone>(
    name: &str,
    groups: &[Group],
    providers: Option<&Providers>,
    status: Option<&ProviderStatus>,
    needing: &[Need<'_>],
    now: &DateTime<Tz>,
) -> LinkState
where
    Tz::Offset: Display,
{
    let Some(group) = groups.iter().find(|group| group.name == name) else {
        return LinkState::Open;
    };
    if group_paused(group, status) {
        return LinkState::Paused;
    }
    let burns = providers
        .iter()
        .flat_map(|providers| &providers.kinds)
        .flat_map(|kind| &kind.groups)
        .find(|used| used.name == group.name)
        .map(|used| used.provider.as_str())
        .filter(|word| !word.is_empty());
    let Some(burns) = burns else {
        return LinkState::Open;
    };
    needing
        .iter()
        .find_map(|need| match need {
            Need::UsedUp {
                provider,
                model,
                resets_at,
                ..
            } if *provider == burns
                && (model.is_empty() || model.eq_ignore_ascii_case(&group.config.model)) =>
            {
                Some(LinkState::UsedUp(when(resets_at, now)))
            }
            _ => None,
        })
        .unwrap_or(LinkState::Open)
}

/// How a band stands among the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tone {
    /// A piece in use: the raised ground.
    Plain,
    /// A piece that is paused or off: the raised ground, its words quiet
    /// (look.md: a paused or off band's words are faint).
    Quiet,
    /// A kind the yard can bring in and does not run: the window's ground
    /// inside a dashed edge.
    Spare,
}

/// A band's shell: full width, in the ground and edge its tone gives. The
/// face goes inside it, and under the face whatever the piece holds besides
/// (a route's ladder, the menu of a provider's row).
pub(crate) fn band_shell(selector: String, tone: Tone, palette: Palette) -> Div {
    let shell = div()
        .debug_selector(move || selector.clone())
        .relative()
        .flex_none()
        .w_full()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_CARD))
        .border_1()
        .overflow_hidden();
    match tone {
        Tone::Plain => shell.bg(palette.raised).border_color(palette.line),
        Tone::Quiet => shell.bg(palette.raised).border_color(palette.line),
        Tone::Spare => shell.border_color(palette.strong).border_dashed(),
    }
}

/// One piece of the Agents view as a band: its name at the left, in the code
/// face, with its lamp before it where it has one and a line under it where
/// there is one, each field as a small caption over its value, and at the
/// right end what the piece offers, which a band that only reads leaves
/// empty. The fields stand in the page's columns ([`COLUMNS`]), and wrap to
/// a line of their own where the pane has no room for them in one.
pub(crate) struct Piece<'a> {
    /// What the band's debug selectors stand under.
    pub selector: String,
    /// The piece's name: a group's, a crew member's, a route's filters.
    pub name: &'a str,
    /// The name's column, the same in every band of the page and as wide
    /// as the page's longest name needs where the band has the room
    /// ([`name_column`]); none where the name has the band's width (a
    /// route's).
    pub width: Option<NameColumn>,
    pub lamp: Option<Lamp>,
    /// A line in quiet words under the name.
    pub under: Option<String>,
    pub tone: Tone,
    /// Each field's label and its value.
    pub fields: Vec<Field>,
    /// The face's least height and the room over and under its line, in
    /// pixels.
    pub height: (f32, f32),
    pub right: Option<AnyElement>,
    /// The band's edge where it is not its tone's: the accent where the
    /// keys walked to it, red at half strength where its last act failed.
    pub edge: Option<gpui::Rgba>,
}

/// A page's name column: its width in rems, and the chars a name shows in
/// it before an ellipsis (all of the longest, where the band has the room).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NameColumn {
    pub width: f32,
    pub chars: usize,
}

/// The least name column, in rems: a lamp and a dozen chars.
const NAME_LEAST: f32 = 7.;

/// The name column of a page whose longest name is `longest` chars, each
/// `share` of a rem at a rem's size, in a band that leaves `room` rems for
/// it: the lamp and its gap, then the longest name whole, where that fits;
/// else the room (and no less than [`NAME_LEAST`]), each name cut to what it
/// holds, its whole under the pointer. A band that put a long name whole
/// past its room would wrap its fields to a line of their own, in every
/// band of the page.
pub(crate) fn fit_names(longest: usize, share: f32, room: f32) -> NameColumn {
    let lamp = (ROW_LAMP + LAMP_GAP) / 16. + 0.25;
    let char_width = share * TYPE_LABEL;
    let whole = lamp + longest as f32 * char_width;
    match whole <= room {
        true => NameColumn {
            width: whole,
            chars: longest,
        },
        false => {
            let width = room.max(NAME_LEAST);
            NameColumn {
                width,
                chars: ((width - lamp) / char_width).floor().max(1.) as usize,
            }
        }
    }
}

/// The room a group's band leaves its name in a pane `pane` rems wide: what
/// the pane's sides, the band's own, its fields' columns, the gaps between
/// its parts and its right end do not take.
pub(crate) fn name_room(pane: f32) -> f32 {
    let columns: f32 = COLUMNS.iter().map(|(_, width, _)| width).sum();
    pane - 3. - 30. / 16. - columns - (COLUMNS.len() + 1) as f32 * BAND_GAP / 16. - BAND_END
}

/// The name column of a page whose bands name `names` in a band with `room`
/// rems for it ([`fit_names`]): the code face's every char is as wide as
/// another, and the text system says how wide, so that the column is what
/// the face draws.
pub(crate) fn name_column<'a>(
    names: impl IntoIterator<Item = &'a str>,
    room: f32,
    mono: Option<&SharedString>,
    cx: &App,
) -> NameColumn {
    let longest = names
        .into_iter()
        .map(|name| name.chars().count())
        .max()
        .unwrap_or(0);
    let system = cx.text_system();
    let face = font(mono.cloned().unwrap_or_else(|| ".SystemUIFont".into()));
    let rem = px(16.);
    // The advance of one char at a rem, as a share of it; a face that cannot
    // say has the common share of a mono face.
    let share = system
        .em_advance(system.resolve_font(&face), rem)
        .map_or(0.6, |advance| f32::from(advance) / f32::from(rem));
    fit_names(longest, share, room)
}

/// A field of a band: its caption over its value, in a cell `width` rems
/// wide that cuts the value at `chars` with its whole behind the pointer.
/// Every value is in the code face at one size, on one baseline.
fn field_cell(
    selector: &str,
    field: Field,
    (width, chars): (f32, usize),
    ink: gpui::Rgba,
    mono: Option<&SharedString>,
    palette: Palette,
) -> AnyElement {
    let shown = shorten(&field.value, chars);
    let whole = field.tooltip.unwrap_or_else(|| field.value.clone());
    let needs_tooltip = shown != field.value || whole != field.value;
    let label = field.label;
    let selector = format!("{selector} {}", label.to_lowercase());
    let value_selector = format!("{selector} value");
    let text = div()
        .debug_selector(move || value_selector.clone())
        .whitespace_nowrap()
        .overflow_hidden()
        .text_color(ink)
        .text_size(rems(TYPE_CODE))
        .line_height(rems(VALUE_LINE))
        .when_some(mono.cloned(), |el, mono| el.font_family(mono))
        .child(shown);
    let cell = div()
        .id(SharedString::from(selector.clone()))
        .debug_selector(move || selector.clone())
        .flex_none()
        .w(rems(width))
        .flex()
        .flex_col()
        .child(
            div()
                .text_size(rems(CAPTION))
                .line_height(rems(CAPTION_LINE))
                .text_color(palette.faint)
                .whitespace_nowrap()
                .child(label.to_string()),
        )
        .child(text);
    match needs_tooltip {
        true => cell
            .tooltip(move |_, cx| cx.new(|_| RailTip(whole.clone())).into())
            .into_any_element(),
        false => cell.into_any_element(),
    }
}

/// Draws a piece as its band: the shell, with the face as its only child, so
/// that a piece that holds more (a route's ladder) goes under it.
pub(crate) fn piece_band(piece: Piece<'_>, mono: Option<&SharedString>, palette: Palette) -> Div {
    let ink = match piece.tone {
        Tone::Quiet | Tone::Spare => palette.faint,
        Tone::Plain => palette.text,
    };
    let selector = piece.selector.clone();
    let shown = match piece.width {
        Some(column) => shorten(piece.name, column.chars),
        None => shorten(piece.name, FILTERS_CHARS),
    };
    let text_selector = format!("{selector} name text");
    let name = div()
        .debug_selector(move || text_selector.clone())
        .whitespace_nowrap()
        .font_weight(FontWeight::MEDIUM)
        .text_color(ink)
        .text_size(rems(TYPE_LABEL))
        .line_height(rems(NAME_LINE))
        .when_some(mono.cloned(), |el, mono| el.font_family(mono))
        // A typed name stands at its width in its column, which holds it
        // whole where the band has the room. A route's name has the band's
        // width, and ends in an ellipsis where it is longer.
        .map(|el| match piece.width {
            Some(_) => el.flex_none(),
            None => el.min_w_0().overflow_hidden(),
        })
        .child(shown);
    let whole = piece.name.to_string();
    let name_cell = div()
        .id(SharedString::from(format!("{selector} name")))
        .debug_selector({
            let selector = format!("{selector} name");
            move || selector.clone()
        })
        .flex()
        .items_center()
        .gap(px(LAMP_GAP))
        .map(|cell| match piece.width {
            Some(column) => cell.flex_none().w(rems(column.width)).max_w_full(),
            None => cell.flex_1().min_w_0(),
        })
        .children(piece.lamp.map(|state| lamp(state, palette)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(name)
                .children(piece.under.map(|words| {
                    let selector = format!("{selector} under");
                    div()
                        .debug_selector(move || selector.clone())
                        .text_size(rems(CAPTION))
                        .line_height(rems(CAPTION_LINE))
                        .whitespace_nowrap()
                        .text_color(palette.faint)
                        .child(words)
                })),
        )
        .tooltip(move |_, cx| cx.new(|_| RailTip(whole.clone())).into());
    // The fields in their columns: one a band has none of is an empty cell
    // where another follows it, so that the next stands where it does in
    // every band, and the members of a manual group stand over the two
    // columns they take the place of.
    let mut fields = piece.fields;
    let mut take = |label: &str| {
        fields
            .iter()
            .position(|field| field.label == label)
            .map(|at| fields.remove(at))
    };
    let members = take(MEMBERS);
    let mut values: Vec<Option<Field>> = COLUMNS.iter().map(|(label, ..)| take(label)).collect();
    debug_assert!(fields.is_empty(), "a field with no column: {fields:?}");
    let end = values
        .iter()
        .rposition(Option::is_some)
        .map_or(0, |at| at + 1)
        .max(if members.is_some() { 3 } else { 0 });
    let mut cells = Vec::new();
    let mut at = 0;
    while at < end {
        let (label, width, chars) = COLUMNS[at];
        match (&members, values[at].take()) {
            (Some(words), _) if label == "Model" => {
                let (_, next, ..) = COLUMNS[at + 1];
                cells.push(field_cell(
                    &selector,
                    words.clone(),
                    (width + BAND_GAP / 16. + next, chars * 2),
                    ink,
                    mono,
                    palette,
                ));
                at += 2;
                continue;
            }
            (_, Some(field)) => cells.push(field_cell(
                &selector,
                field,
                (width, chars),
                ink,
                mono,
                palette,
            )),
            (_, None) => cells.push(div().flex_none().w(rems(width)).into_any_element()),
        }
        at += 1;
    }
    let (least, pad) = piece.height;
    band_shell(selector, piece.tone, palette)
        .when_some(piece.edge, |shell, edge| shell.border_color(edge))
        .child(
            div()
                .w_full()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_y(px(4.))
                .pl(px(16.))
                .pr(px(12.))
                .py(px(pad))
                .min_h(px(least))
                // The gap after each cell is its own margin: gpui's layout
                // places the items of a wrapping row with no column gap and
                // still takes the gaps out of the right end's auto margin,
                // which then stood short of the band's edge.
                .child(name_cell.mr(px(BAND_GAP)))
                .children(
                    cells
                        .into_iter()
                        .map(|cell| div().flex_none().mr(px(BAND_GAP)).child(cell)),
                )
                .children(
                    piece
                        .right
                        .map(|right| div().flex_none().ml_auto().child(right)),
                ),
        )
}

/// The room a band that only reads keeps at its right end for the controls
/// that edit it ([`BAND_END`]).
fn end_room() -> AnyElement {
    div().flex_none().w(rems(BAND_END)).into_any_element()
}

/// A page's heading over its bands: a name in the section role, and what is
/// counted under it in quiet words.
fn heading(selector: String, name: &str, count: String, palette: Palette) -> Div {
    let head = div()
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(rems(TYPE_LABEL))
        .child(name.to_string());
    div()
        .debug_selector(move || selector.clone())
        .flex()
        .items_baseline()
        .gap(px(10.))
        .child(head)
        .child(meta_line(count, palette))
}

/// What a page knows of the read it draws: whether it is out, whether any
/// answer came, why the last failed, and whether the yard has no such call.
struct Read<'a> {
    out: bool,
    read: bool,
    notice: Option<&'a str>,
    unserved: bool,
}

/// The quiet read lines that stand before a Groups result in the scroll:
/// `read_lines` adds the same rows before the bands do.
fn read_line_count(read: &Read<'_>) -> usize {
    if read.unserved {
        return 1;
    }
    usize::from(asking(read.out, read.read, read.notice.is_some()))
        + usize::from(read.notice.is_some())
}

/// The child index of a group row in the Groups page's tracked scroll.
pub(crate) fn group_scroll_item(model: &Model, name: &str) -> Option<usize> {
    let groups = model.groups()?;
    let group = groups
        .iter()
        .filter(|group| agent_group(group))
        .position(|group| group.name == name)?;
    let read = Read {
        out: model.groups_asking(),
        read: true,
        notice: model.groups_notice(),
        unserved: model.groups_unserved(),
    };
    Some(read_line_count(&read) + group)
}

/// The quiet lines a list read leaves above its bands: that the yard is
/// asked, that the read failed in its words, or `too_old`, that the yard has
/// no such call, in plain words and no red. `selector` is what the first
/// stands under.
fn read_lines(
    body: Stateful<Div>,
    selector: &'static str,
    too_old: &str,
    read: Read<'_>,
    palette: Palette,
    extra_gap: f32,
) -> Stateful<Div> {
    let mut body = body;
    if read.unserved {
        return body.child(quiet("agents too old", too_old.to_string(), palette).mb(px(extra_gap)));
    }
    if asking(read.out, read.read, read.notice.is_some()) {
        body = body.child(quiet(selector, ASKING.to_string(), palette).mb(px(extra_gap)));
    }
    if let Some(notice) = read.notice {
        body = body.child(quiet("agents notice", notice.to_string(), palette).mb(px(extra_gap)));
    }
    body
}

impl Footplate {
    /// Whether the Agents view stands where the conversation is: it was
    /// opened, and the yard answers and offers it. It is one live yard's: a
    /// yard that is away shows none (and it is shut when another is shown),
    /// and neither does a window that is not the operator's.
    pub(crate) fn agents_shown(&self) -> bool {
        self.agents_open
            && self.down.is_none()
            && self.model.as_ref().is_some_and(Model::providers_offered)
    }

    /// Shows the Agents view where the conversation is, or what was open
    /// again, as a press on its item does. Opening it asks the yard, which
    /// shows what it last read meanwhile; one sheet stands at a time, so the
    /// settings shut. While it shows the window holds the keys, and esc
    /// goes back.
    pub(crate) fn toggle_agents(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.shut_menu();
        let opening = !self.agents_shown();
        if opening
            && (self.down.is_some() || !self.model.as_ref().is_some_and(Model::providers_offered))
        {
            return;
        }
        self.agents_open = opening;
        // What a page left of its last act goes with the view.
        self.next_provider_act();
        self.agents_band = None;
        // One sheet stands at a time.
        self.settings_open = false;
        self.sheet_changed(cx);
        if opening {
            self.change(cx, Model::ask_agents);
        }
        let conversation = self.model.as_ref().and_then(|m| m.selected_conversation());
        let focus = match conversation {
            Some(_) if !self.sheet_open() => self.line.focus_handle(cx),
            _ => self.focus.clone(),
        };
        window.focus(&focus);
        cx.notify();
    }

    /// Whether the Agent groups entry stands in the view: its keys walk its
    /// bands and pull their switches.
    pub(crate) fn agent_groups_shown(&self) -> bool {
        self.agents_shown() && self.agents_entry == AgentsEntry::Groups
    }

    /// The names of the bands the keys walk, in the page's order.
    fn agent_group_names(&self) -> Vec<String> {
        (self
            .model
            .as_ref()
            .and_then(Model::groups)
            .unwrap_or_default())
        .iter()
        .filter(|group| agent_group(group))
        .map(|group| group.name.clone())
        .collect()
    }

    /// Each act on the page ends what the last one left: a refused pull's
    /// popover, and an open menu.
    pub(crate) fn next_act(&mut self) {
        self.next_provider_act();
    }

    /// The bands the keys walk on the entry shown, in the page's order: the
    /// agent groups by name on Agent groups, the Providers bands by their
    /// menu's key, and none on Routing.
    fn walked_names(&self, entry: AgentsEntry) -> Vec<String> {
        match entry {
            AgentsEntry::Groups => self.agent_group_names(),
            AgentsEntry::Providers => (self.provider_band_acts().into_iter())
                .map(|band| band.key)
                .collect(),
            AgentsEntry::Routing => Vec::new(),
        }
    }

    /// Tab and shift-tab in the view: on Agent groups and Providers the next
    /// or the previous band ([`walk`]), and past its first or last band, or
    /// on Routing, the next or the previous entry, round the ends. Arriving
    /// on an entry with bands the walk stands on its first band, or its last
    /// coming back.
    pub(crate) fn step_agents(&mut self, by: isize, cx: &mut Context<Self>) {
        self.next_act();
        let names = self.walked_names(self.agents_entry);
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        if let Some(band) = walk(&names, self.agents_band.as_deref(), by) {
            self.agents_band = Some(band.to_string());
            cx.notify();
            return;
        }
        self.agents_entry = match by < 0 {
            true => self.agents_entry.previous(),
            false => self.agents_entry.next(),
        };
        let names = self.walked_names(self.agents_entry);
        self.agents_band = match by < 0 {
            false => names.first().cloned(),
            true => names.last().cloned(),
        };
        cx.notify();
    }

    /// The band the keys act on: the one walked to, else the one whose menu
    /// stands open, on the entry shown.
    fn acted_band(&self) -> Option<String> {
        let names = self.walked_names(self.agents_entry);
        self.agents_band
            .clone()
            .or_else(|| match self.agents_entry {
                AgentsEntry::Groups => (self.providers_menu.as_deref())
                    .and_then(|key| key.strip_prefix("group "))
                    .map(str::to_string),
                _ => self.providers_menu.clone(),
            })
            .filter(|name| names.contains(name))
    }

    /// Space: the band walked to has its switch pulled, an agent group's or
    /// a provider's of one kind.
    pub(crate) fn pull_walked(&mut self, cx: &mut Context<Self>) {
        let Some(name) = self.acted_band() else {
            return;
        };
        if self.agents_entry == AgentsEntry::Providers {
            let acts = self.provider_band_acts();
            let Some((kind, read)) = acts
                .iter()
                .find(|band| band.key == name)
                .and_then(|band| band.switch.clone())
            else {
                return;
            };
            let on = match self.providers_pulled.as_ref() {
                Some((pulled, on)) if *pulled == kind => *on,
                _ => read,
            };
            return self.pull_provider(&kind, !on, cx);
        }
        let Some(model) = self.model.as_ref() else {
            return;
        };
        let Some(group) = (model.groups().unwrap_or_default())
            .iter()
            .find(|group| group.name == name)
        else {
            return;
        };
        let on = switch_on(group, model.provider_status(), self.agents_pulled.as_ref());
        self.pull_group(&name, !on, cx);
    }

    /// R: the walked band's routes, as its menu's item.
    pub(crate) fn show_walked_routes(&mut self, cx: &mut Context<Self>) {
        if let Some(name) = self.acted_band() {
            match self.agents_entry {
                AgentsEntry::Providers => self.show_provider_routes(&name, cx),
                _ => self.show_group_routes(&name, cx),
            }
        }
    }

    /// G on Providers: the walked band's groups, as its menu's item.
    pub(crate) fn show_walked_groups(&mut self, cx: &mut Context<Self>) {
        if self.agents_entry != AgentsEntry::Providers {
            return;
        }
        if let Some(key) = self.acted_band() {
            self.show_provider_groups(&key, cx);
        }
    }

    /// `.`: the walked band's ⋯ menu opens, or shuts again (the frame's H7).
    pub(crate) fn walked_menu(&mut self, cx: &mut Context<Self>) {
        let Some(name) = self.agents_band.clone() else {
            return;
        };
        if !self.walked_names(self.agents_entry).contains(&name) {
            return;
        }
        match self.agents_entry {
            AgentsEntry::Providers => self.toggle_providers_menu(&name, cx),
            AgentsEntry::Groups => self.toggle_group_menu(&name, cx),
            AgentsEntry::Routing => {}
        }
    }

    /// ⌘R (Ctrl+R) on Providers: Ask its limits again.
    pub(crate) fn walked_limits(&mut self, cx: &mut Context<Self>) {
        if self.agents_entry == AgentsEntry::Providers {
            self.ask_limits_again(cx);
        }
    }

    /// ⌘⌫ (Ctrl+Backspace) on Providers: the walked band's Remove sign-in…,
    /// where it offers one; its popover asks before anything is removed.
    pub(crate) fn walked_remove(&mut self, cx: &mut Context<Self>) {
        if self.agents_entry != AgentsEntry::Providers {
            return;
        }
        let Some(key) = self.acted_band() else {
            return;
        };
        let acts = self.provider_band_acts();
        if let Some((kind, _)) = acts
            .iter()
            .find(|band| band.key == key)
            .and_then(|band| band.removes.first())
        {
            let kind = kind.clone();
            self.confirm_remove(&kind, cx);
        }
    }

    /// Copy (⌘C, Ctrl+C) on the Agent groups entry: the walked band's
    /// command, as its menu's item; false where no band is walked to, and
    /// the window's own copy goes on.
    pub(crate) fn copy_walked(&mut self, cx: &mut Context<Self>) -> bool {
        match self
            .agent_groups_shown()
            .then(|| self.acted_band())
            .flatten()
        {
            Some(name) => {
                self.copy_group_command(&name, cx);
                true
            }
            None => false,
        }
    }

    /// A group's ⋯ menu stands open, or shuts again: one at a time, with
    /// the Providers bands' menus.
    pub(crate) fn toggle_group_menu(&mut self, name: &str, cx: &mut Context<Self>) {
        let key = menu_key(name);
        let open = self.providers_menu.as_deref() == Some(key.as_str());
        self.next_act();
        if !open {
            self.providers_menu = Some(key);
        }
        cx.notify();
    }

    /// A pull of a group's switch: it stands as pulled at once, and the yard
    /// is asked to pause or resume the group, with no card and no question.
    /// Nothing while a pull is out, or where the model asks nothing (a
    /// window not the operator's, a group not read).
    pub(crate) fn pull_group(&mut self, name: &str, on: bool, cx: &mut Context<Self>) {
        self.next_act();
        if self.agents_pulled.is_some() {
            cx.notify();
            return;
        }
        let effects = (self.model.as_ref()).map_or_else(Vec::new, |m| m.pull_group(name, on));
        if !effects.is_empty() {
            self.agents_pulled = Some((name.to_string(), on));
            self.change(cx, move |_| effects);
        }
        cx.notify();
    }

    /// The yard's answer to a pull of the open yard's: the switch stands as
    /// the group now reads; a refusal, or a call that got no answer, leaves
    /// it as it was read and says why at the band, until the next act.
    pub(crate) fn group_pulled(
        &mut self,
        session: u64,
        name: &str,
        refused: Option<crate::api::Error>,
        cx: &mut Context<Self>,
    ) {
        if session != self.session {
            return;
        }
        if self
            .agents_pulled
            .as_ref()
            .is_some_and(|(out, _)| out == name)
        {
            self.agents_pulled = None;
        }
        if let Some(err) = refused {
            self.agents_failed = Some((name.to_string(), err.to_string()));
        }
        cx.notify();
    }

    /// Show its routes: Routing, at the stage of the first route whose links
    /// name the group (its first stage where none does).
    pub(crate) fn show_group_routes(&mut self, name: &str, cx: &mut Context<Self>) {
        self.next_act();
        let Some(model) = self.model.as_ref() else {
            return;
        };
        self.agents_stage = routes_stage(&routed(model), name).map(str::to_string);
        self.agents_entry = AgentsEntry::Routing;
        self.agents_band = None;
        cx.notify();
    }

    /// Copy command: `yardr group show <name>` on the clipboard.
    pub(crate) fn copy_group_command(&mut self, name: &str, cx: &mut Context<Self>) {
        self.next_act();
        cx.write_to_clipboard(ClipboardItem::new_string(group_command(name)));
        cx.notify();
    }

    /// The rail's Agents, above Feedback or the gear, where the yard serves
    /// the call to an operator's window: its word alone, in the size of the
    /// labels under the other tiles, as Feedback's is, and for the same
    /// reason: a tile with a glyph would not leave the foot room at the
    /// window's least height. Its one mark is a small dot in the accent at
    /// the tile's top right, where a kind needs the person; else the word is
    /// as quiet as the gear's. It stands dimmed and inert while the yard is
    /// away, as the modes do, and with no dot: what it last read says
    /// nothing of a yard that cannot be asked.
    pub(crate) fn agents_tile(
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
            .id("agents")
            .debug_selector(|| "agents tile".to_string())
            .w(px(RAIL_TILE))
            .rounded_md()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .py_1()
            .mt_1()
            .when(self.agents_shown(), |el| el.bg(palette.open))
            .when(live, |el| {
                el.cursor_pointer()
                    .hover(|style| style.bg(palette.hover))
                    .on_click(cx.listener(|this, _, window, cx| this.toggle_agents(window, cx)))
            })
            .tooltip(move |_, cx| cx.new(|_| RailTip(words.clone())).into())
            .child(
                div()
                    .debug_selector(|| "agents tile label".to_string())
                    .flex_none()
                    .text_size(px(RAIL_LABEL))
                    .text_color(color)
                    .child("Agents"),
            )
            // The mark: the mode badges' accent, with no count. It stands
            // clear of the word's last letter, in the tile's corner.
            .children(marked(live, needing).then(|| {
                div()
                    .debug_selector(|| "agents tile dot".to_string())
                    .absolute()
                    .top(px(2.))
                    .right(px(2.))
                    .size(px(RAIL_DOT))
                    .rounded_full()
                    .bg(palette.accent)
            }))
    }

    /// The view's list: its three entries in the list column's rows, the
    /// chosen one filled as the open row of a mode's list is, a press on one
    /// showing it, each with what it holds counted under its name in quiet
    /// words once the yard has answered. "Providers" carries the rail item's
    /// dot at its right end where a kind needs the person. While "Routing"
    /// shows, its stages stand under it, each with its count of routes, and
    /// a press on one shows its routes.
    ///
    /// The rows stand in a scroll of their own and not in the modes' list
    /// body: that one tracks the handle which keeps where the modes' lists
    /// stood, and a list of three rows would take that to the top, so the
    /// list of the mode under the view would stand there when it is shut.
    pub(crate) fn agents_list(
        &self,
        model: &Model,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let live = self.down.is_none();
        let now = chrono::Utc::now();
        let needing = model.providers_needing(&now).len();
        let dot = marked(live, needing);
        let status = model.provider_status();
        let stages = routed(model);
        let count = |entry: AgentsEntry| -> Option<String> {
            match entry {
                AgentsEntry::Providers => model
                    .providers()
                    .map(|providers| providers_count(blocks(providers).len(), needing)),
                AgentsEntry::Groups => model.groups().map(|groups| {
                    let (agents, paused) = agent_counts(groups, status);
                    groups_count(agents, paused)
                }),
                AgentsEntry::Routing => model
                    .routes()
                    .map(|_| routes_count(stages.iter().map(|(_, routes)| routes.len()).sum())),
            }
        };
        let mut rows: Vec<AnyElement> = Vec::new();
        for entry in AgentsEntry::ALL {
            let id = format!("agents entry {}", entry.key());
            let count_selector = format!("{id} count");
            rows.push(
                row_shell(id, self.agents_entry == entry, palette)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.agents_entry = entry;
                        // A menu or a popover stands over its band: it goes
                        // with the entry, and so does the walk.
                        this.next_provider_act();
                        this.agents_band = None;
                        cx.notify();
                    }))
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
                                    .child(entry.name()),
                            )
                            .children(count(entry).map(|words| {
                                meta_line(words, palette)
                                    .debug_selector(move || count_selector.clone())
                            })),
                    )
                    .when(entry == AgentsEntry::Providers && dot, |el| {
                        el.child(
                            div()
                                .debug_selector(|| "agents entry dot".to_string())
                                .flex_none()
                                .size(px(RAIL_DOT))
                                .rounded_full()
                                .bg(palette.accent),
                        )
                    })
                    .into_any_element(),
            );
            if entry == AgentsEntry::Routing && self.agents_entry == AgentsEntry::Routing {
                let shown = shown_stage(&stages, self.agents_stage.as_deref());
                let mono = select::mono(cx);
                for (stage, routes) in &stages {
                    rows.push(
                        self.stage_row(
                            stage,
                            routes.len(),
                            Some(*stage) == shown,
                            &mono,
                            palette,
                            cx,
                        )
                        .into_any_element(),
                    );
                }
            }
        }
        div()
            .id("agents rows")
            .debug_selector(|| "agents rows".to_string())
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .py_1()
            .children(rows)
    }

    /// A stage's row under "Routing": its name as the flows have it, in the
    /// code face, and its count of routes at the right; filled where it is
    /// the stage shown, and a press shows it.
    fn stage_row(
        &self,
        stage: &str,
        routes: usize,
        shown: bool,
        mono: &Option<SharedString>,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let id = format!("agents stage {stage}");
        let count_selector = format!("{id} count");
        let picked = stage.to_string();
        div()
            .id(SharedString::from(id.clone()))
            .debug_selector(move || id.clone())
            .mx_1()
            .mb(px(1.))
            .pl(px(22.))
            .pr(px(10.))
            .py(px(5.))
            .rounded_md()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .cursor_pointer()
            .text_size(rems(TYPE_CODE))
            .when_some(mono.clone(), |el, mono| el.font_family(mono))
            .text_color(match shown {
                true => palette.text,
                false => palette.faint,
            })
            .when(shown, |el| el.bg(palette.open))
            .when(!shown, |el| el.hover(|style| style.bg(palette.hover)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.agents_stage = Some(picked.clone());
                cx.notify();
            }))
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(shorten(stage, 24)),
            )
            .child(
                div()
                    .debug_selector(move || count_selector.clone())
                    .flex_none()
                    .text_color(palette.faint)
                    .child(routes.to_string()),
            )
    }

    /// The chosen entry's pane, beside the list column and to the window's
    /// right edge, as a mode's pane stands beside its list (Decide's
    /// Grants): a head with the entry's name and its counts as pills at the
    /// right, then what the yard last read as the entry shows it, as one
    /// column that scrolls. It starts at the window's top as a mode's pane
    /// does, its head in the title bar's strip: the column beside it has the
    /// band that keeps the traffic lights clear. It has no way back of its
    /// own: esc, the rail's item, the gear, a mode or a row shut the view;
    /// and no foot. `pane` is its width in pixels and `rem` the window's
    /// rem, which say whether a provider's band has the room for its one
    /// line or, as at the window's floor, lets its name block take what the
    /// line leaves; and the groups' names column the room its bands leave.
    pub(crate) fn talk_agents(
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
        let narrow = !ledger_fits(pane, rem);
        // The head's counts, as the list says them: a count of nothing is not
        // drawn, but for the first, which says what the pane is of.
        let mut pills: Vec<Div> = Vec::new();
        match self.agents_entry {
            // The Providers head's pills count the bands its page draws, and
            // come with them, below.
            AgentsEntry::Providers => {}
            AgentsEntry::Groups => {
                if let Some(groups) = model.groups() {
                    let (agents, paused) = agent_counts(groups, status);
                    pills.push(count_pill(
                        "agents pill on".into(),
                        agents - paused,
                        Lamp::Ok,
                        palette,
                    ));
                    pills.push(count_pill(
                        "agents pill paused".into(),
                        paused,
                        Lamp::Paused,
                        palette,
                    ));
                }
            }
            AgentsEntry::Routing => {
                if model.routes().is_some() {
                    pills.push(pill(
                        "agents pill routes",
                        routes_count(routed(model).iter().map(|(_, routes)| routes.len()).sum()),
                        false,
                        false,
                        palette,
                    ));
                }
            }
        }
        // Each entry's body has an id of its own, so that a scroll in one is
        // not carried to the other.
        let body = div()
            .id(("agents pane", self.agents_entry as usize))
            .debug_selector(|| "agents pane".to_string())
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_y_scroll()
            .when(self.agents_entry == AgentsEntry::Groups, |el| {
                el.track_scroll(&self.agents_groups_scroll)
            })
            .when(narrow, |el| el.px(px(14.)).py_4())
            .when(!narrow, |el| el.px_6().py_5())
            .flex()
            .flex_col()
            .gap_4()
            .when(self.agents_entry == AgentsEntry::Groups, |el| {
                el.gap(px(BANDS_GAP))
            });
        let body = match self.agents_entry {
            AgentsEntry::Providers => {
                // The quiet line, over what was read or alone before any
                // read; and a read that failed says so over what it left, in
                // the Line window's way: plain words, no red. What the status
                // says needs the person stands before the yard has answered
                // `Providers`, which runs its agents and takes its time: the
                // rail's dot says so already.
                let mut body = body;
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
                let failed = self.providers_failed.as_ref().and_then(|(kind, step)| {
                    let words = model.provider_step_refused(kind)?;
                    Some((kind.as_str(), *step, words))
                });
                let (body, counts) = providers_available(
                    body,
                    model,
                    &needing,
                    providers,
                    status,
                    narrow,
                    PageActs {
                        open: self.providers_menu.as_deref(),
                        confirm: self.providers_confirm.as_deref(),
                        failed,
                        pulled: self.providers_pulled.as_ref(),
                        focused: self.agents_band.as_deref(),
                    },
                    palette,
                    cx,
                );
                // The head's count pills (the frame's H1): green, red and
                // hollow, adding up to the bands.
                // Each pill's selector carries its number, so that a test
                // reads the count the head draws.
                if providers.is_some() || counts != LampCounts::default() {
                    for (word, count, state) in [
                        ("on", counts.green, Lamp::Ok),
                        ("red", counts.red, Lamp::Failed),
                        ("off", counts.hollow, Lamp::Off),
                    ] {
                        pills.push(count_pill(
                            format!("providers pill {word} {count}"),
                            count,
                            state,
                            palette,
                        ));
                    }
                }
                body
            }
            AgentsEntry::Groups => self.groups_page(body, model, pane / rem, palette, cx),
            AgentsEntry::Routing => routing_page(
                body,
                model,
                self.agents_stage.as_deref(),
                &needing,
                palette,
                cx,
            ),
        };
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
                    .debug_selector(|| "agents head".to_string())
                    .flex_none()
                    .text_size(rems(TYPE_TITLE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.agents_entry.name()),
            )
            .child(div().flex_1())
            .children(pills);
        // The key hint bar: the keys that act on the page, where any does.
        let foot = match self.agents_entry {
            AgentsEntry::Groups => (model.groups())
                .is_some_and(|groups| groups.iter().any(agent_group))
                .then(|| key_bar(&[("tab", "switch"), ("space", "pull")], narrow, palette, cx)),
            AgentsEntry::Providers => (!self.provider_band_acts().is_empty()).then(|| {
                key_bar(
                    &[
                        ("tab", "switch"),
                        ("space", "pull"),
                        (".", "menu"),
                        ("G", "its groups"),
                        ("R", "its routes"),
                    ],
                    narrow,
                    palette,
                    cx,
                )
            }),
            AgentsEntry::Routing => None,
        };
        div()
            .debug_selector(|| "agents content".to_string())
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .children(self.reconnect_strip(palette))
            .child(head)
            .child(body)
            .children(foot)
    }
}

/// A count of the page head, as look.md's head has it: a lamp and its
/// number in the meta role, green for what runs and a hollow ring for what
/// is paused (`● 14  ○ 9`).
fn count_pill(selector: String, count: usize, state: Lamp, palette: Palette) -> Div {
    div()
        .debug_selector(move || selector.clone())
        .flex_none()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(rems(TYPE_META))
        .text_color(palette.faint)
        .child(lamp(state, palette))
        .child(count.to_string())
}

/// A key in a chip, as a move button's is: the code face, on the raised
/// ground in the strong edge.
fn key_chip(key: &str, palette: Palette, cx: &App) -> Div {
    div()
        .flex_none()
        .px(px(5.))
        .rounded(px(4.))
        .border_1()
        .border_color(palette.strong)
        .bg(palette.raised)
        .text_size(rems(CAPTION))
        .line_height(rems(1.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(palette.text)
        .when_some(select::mono(cx), |el, mono| el.font_family(mono))
        .child(key.to_string())
}

/// The page's foot (look.md's key hint bar): one line under a hairline,
/// each key that acts on the page now in a chip with its word after it.
fn key_bar(keys: &[(&str, &str)], narrow: bool, palette: Palette, cx: &App) -> Div {
    key_bar_of("agents", keys, narrow, palette, cx)
}

/// A page's key hint bar, its selectors under `page` (`<page> keys`, and
/// `<page> key <key>` for each): the Agents view's and Decide's.
pub(crate) fn key_bar_of(
    page: &'static str,
    keys: &[(&str, &str)],
    narrow: bool,
    palette: Palette,
    cx: &App,
) -> Div {
    div()
        .debug_selector(move || format!("{page} keys"))
        .overflow_hidden()
        .flex_none()
        .h(px(FOOT_HIGH))
        .flex()
        .items_center()
        .gap(px(18.))
        .when(narrow, |el| el.px(px(14.)))
        .when(!narrow, |el| el.px_6())
        .border_t_1()
        .border_color(palette.line)
        .text_size(rems(TYPE_META))
        .text_color(palette.faint)
        .children(keys.iter().map(|(key, word)| {
            let selector = format!("{page} key {key}");
            div()
                .debug_selector(move || selector.clone())
                .flex()
                .items_center()
                .gap(px(5.))
                .child(key_chip(key, palette, cx))
                .child(word.to_string())
        }))
}

/// The gap between a fitted bar's keys: narrower than the Agents view's,
/// as Decide's frames draw their longer bar.
const FIT_GAP: f32 = 8.;

/// A key hint bar that holds what fits of its keys and drops the rest
/// whole, from the end, never half a key: the keys wrap in a box one bar
/// high, and the lines past the first are clipped. Decide's bar, whose keys
/// may outrun a narrow pane; the caller may add what stands at its right.
pub(crate) fn key_bar_fitted(
    page: &'static str,
    keys: &[(&str, &str)],
    palette: Palette,
    cx: &App,
) -> Div {
    div()
        .debug_selector(move || format!("{page} keys"))
        .overflow_hidden()
        .flex_none()
        .h(px(FOOT_HIGH))
        .flex()
        .items_center()
        .gap(px(FIT_GAP))
        .px_6()
        .border_t_1()
        .border_color(palette.line)
        .text_size(rems(TYPE_META))
        .text_color(palette.faint)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h(px(FOOT_HIGH))
                .overflow_hidden()
                .flex()
                .flex_wrap()
                .gap_x(px(FIT_GAP))
                .children(keys.iter().map(|(key, word)| {
                    let selector = format!("{page} key {key}");
                    div()
                        .debug_selector(move || selector.clone())
                        .flex_none()
                        .h(px(FOOT_HIGH))
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .child(key_chip(key, palette, cx))
                        .child(word.to_string())
                })),
        )
}

/// The panel a ⋯ menu and a refused pull's popover stand in (look.md: the
/// make of Build's panel), floating under its control with the notch toward
/// it, its right edge `right` pixels in from the control's. The frame's
/// ground and edge are the hover ground and the strong edge, a step over
/// the raised band it floats on.
pub(crate) fn float_panel(selector: String, right: f32, palette: Palette) -> Div {
    let (fill, edge) = (palette.hover, palette.strong);
    div()
        .debug_selector(move || selector.clone())
        .occlude()
        .relative()
        .mt(px(HANG))
        .rounded(px(RADIUS_CARD))
        .border_1()
        .border_color(edge)
        .bg(fill)
        .shadow(vec![gpui::BoxShadow {
            color: palette.shadow.into(),
            offset: gpui::point(px(0.), px(10.)),
            blur_radius: px(30.),
            spread_radius: px(0.),
        }])
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_notch(bounds.origin, fill, edge, window),
            )
            .absolute()
            .top(px(-BUILD_NOTCH_HIGH))
            .right(px(right - BUILD_NOTCH_WIDE / 2.))
            .w(px(BUILD_NOTCH_WIDE))
            .h(px(BUILD_NOTCH_HIGH + 1.)),
        )
}

/// The "Agent groups" entry: a band for each group an agent runs in, in the
/// store's order, each with its ⋯ and its switch at its right end, then the
/// crew members under a heading of their own, each with its harness and its
/// model. The names stand in one column as wide as the longest needs, and
/// no narrower than the frame's, where the pane, `pane` rems wide, has the
/// room. Where the yard has neither, one quiet line says so.
impl Footplate {
    fn groups_page(
        &self,
        body: Stateful<Div>,
        model: &Model,
        pane: f32,
        palette: Palette,
        cx: &mut Context<Footplate>,
    ) -> Stateful<Div> {
        let mono = select::mono(cx);
        let providers = model.providers();
        let status = model.provider_status();
        let now = Utc::now();
        let needing = model.providers_needing(&now);
        let cards = model.step_cards();
        let read = Read {
            out: model.groups_asking(),
            read: model.groups().is_some(),
            notice: model.groups_notice(),
            unserved: model.groups_unserved(),
        };
        let mut body = read_lines(
            body,
            "agents asking",
            model::GROUPS_TOO_OLD,
            read,
            palette,
            10.,
        );
        let groups: Vec<&Group> = (model.groups().unwrap_or_default())
            .iter()
            .filter(|group| agent_group(group))
            .collect();
        if model.groups().is_some() && groups.is_empty() {
            body = body.child(quiet("agents groups none", NO_GROUPS.to_string(), palette));
        }
        // The crew members run a harness too, and are no group's: a short
        // section at the end, one band each. They stand in what `Providers`
        // answers, so a yard that has not answered shows none.
        let crew = providers.map(crew).unwrap_or_default();
        let room = name_room(pane);
        let mut width = name_column(
            groups
                .iter()
                .map(|group| group.name.as_str())
                .chain(crew.iter().map(|used| used.name)),
            room,
            mono.as_ref(),
            cx,
        );
        width.width = width.width.max(GROUP_NAMES.min(room));
        let bands: Vec<AnyElement> = groups
            .iter()
            .map(|group| {
                let on = switch_on(group, status, self.agents_pulled.as_ref());
                let failed = self
                    .agents_failed
                    .as_ref()
                    .filter(|(name, _)| *name == group.name)
                    .map(|(_, words)| words.as_str());
                let fix =
                    failed.and_then(|_| group_fix(group, providers, &needing, status, &cards));
                let focused = self.agents_band.as_deref() == Some(group.name.as_str());
                let right = self.group_end(group, on, failed, fix, palette, cx);
                piece_band(
                    Piece {
                        selector: format!("agents group {}", group.name),
                        name: &group.name,
                        width: Some(width),
                        lamp: Some(match (failed.is_some(), on) {
                            (true, _) => Lamp::Failed,
                            (false, true) => Lamp::Ok,
                            (false, false) => Lamp::Paused,
                        }),
                        under: (!on).then(|| "paused".to_string()),
                        tone: match on {
                            true => Tone::Plain,
                            false => Tone::Quiet,
                        },
                        fields: group_fields(group, providers),
                        height: (GROUP_FACE, GROUP_PAD),
                        right: Some(right),
                        edge: match (failed.is_some(), focused) {
                            (true, _) => Some(failed_edge(palette)),
                            (false, true) => Some(palette.accent),
                            (false, false) => None,
                        },
                    },
                    mono.as_ref(),
                    palette,
                )
                .into_any_element()
            })
            .collect();
        body = body.children(bands);
        if !crew.is_empty() {
            body = body.child(
                heading(
                    "agents crew".to_string(),
                    CREW,
                    counted(crew.len(), "member", "members"),
                    palette,
                )
                .mt(px(10.)),
            );
            body = body.children(crew.into_iter().enumerate().map(|(index, used)| {
                piece_band(
                    Piece {
                        selector: format!("agents crew {}", used.name),
                        name: used.name,
                        width: Some(width),
                        lamp: Some(Lamp::Ok),
                        under: None,
                        tone: Tone::Plain,
                        fields: crew_fields(&used),
                        height: (GROUP_FACE, GROUP_PAD),
                        right: Some(end_room()),
                        edge: None,
                    },
                    mono.as_ref(),
                    palette,
                )
                .when(index == 0, |el| el.mt(px(10.)))
            }));
        }
        body
    }

    /// An agent group's right end: its ⋯, with its menu floating under it
    /// while it stands open, and its switch, with the popover of a refused
    /// pull floating under it while it stands. Nothing of the page moves for
    /// either.
    fn group_end(
        &self,
        group: &Group,
        on: bool,
        failed: Option<&str>,
        fix: Option<(String, Next, String)>,
        palette: Palette,
        cx: &mut Context<Footplate>,
    ) -> AnyElement {
        let name = group.name.clone();
        let key = menu_key(&name);
        let open = self.providers_menu.as_deref() == Some(key.as_str());
        let dots = dots_button(format!("agents group {name} menu"), open, palette).on_click(
            cx.listener({
                let name = name.clone();
                move |this, _, _, cx| this.toggle_group_menu(&name, cx)
            }),
        );
        let dots = div().relative().flex_none().child(dots).when(open, |el| {
            el.child(hang(DOTS, group_menu(&name, DOTS / 2., palette, cx)))
        });
        let switch = switch_control(
            format!("agents group {name} switch"),
            on,
            switch_tip(group),
            palette,
        )
        .on_click(cx.listener({
            let name = name.clone();
            move |this, _, _, cx| this.pull_group(&name, !on, cx)
        }));
        let switch = div()
            .relative()
            .flex_none()
            .child(switch)
            .when_some(failed, |el, words| {
                el.child(hang(
                    SWITCH_HIGH,
                    why_panel(
                        format!("agents group {name}"),
                        went_back(&name, on),
                        words,
                        fix,
                        SWITCH_WIDE / 2.,
                        palette,
                        cx,
                    ),
                ))
            });
        div()
            .flex_none()
            .w(rems(BAND_END))
            .flex()
            .items_center()
            .justify_end()
            .gap(px(END_GAP))
            .child(dots)
            .child(switch)
            .into_any_element()
    }
}

/// What floats under a control `top` pixels high, at its right edge: a
/// point at its bottom right that `panel` hangs from, held inside the
/// window, over the page, so that nothing of the page moves for it.
pub(crate) fn hang(top: f32, panel: impl IntoElement) -> Div {
    div()
        .absolute()
        .top(px(top))
        .right_0()
        .size_0()
        .child(deferred(anchored().anchor(Corner::TopRight).child(panel)))
}

/// A band's ⋯ (look.md's floating menu's control): square, quiet, filled
/// while its menu stands open. The caller says what a press does.
pub(crate) fn dots_button(selector: String, open: bool, palette: Palette) -> Stateful<Div> {
    div()
        .id(SharedString::from(selector.clone()))
        .debug_selector(move || selector.clone())
        .flex_none()
        .size(px(DOTS))
        .rounded(px(RADIUS_CONTROL))
        .flex()
        .items_center()
        .justify_center()
        .text_size(rems(TYPE_LABEL))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .map(|el| match open {
            true => el.bg(palette.open).text_color(palette.text),
            false => el
                .text_color(palette.faint)
                .hover(|style| style.bg(palette.hover).text_color(palette.text)),
        })
        .child("\u{22ef}")
}

/// A band's switch (look.md: a switch for two states, which acts at once):
/// the accent's track with its knob at the right while on, the strong
/// edge's with it at the left while off; what it does is under the pointer.
/// The knob's selector says which way it stands (`<selector> on`). The
/// caller says what a pull does.
pub(crate) fn switch_control(
    selector: String,
    on: bool,
    tip: String,
    palette: Palette,
) -> Stateful<Div> {
    let knob = format!("{selector} {}", if on { "on" } else { "off" });
    div()
        .id(SharedString::from(selector.clone()))
        .debug_selector(move || selector.clone())
        .flex_none()
        .relative()
        .w(px(SWITCH_WIDE))
        .h(px(SWITCH_HIGH))
        .rounded(px(SWITCH_HIGH / 2.))
        .cursor_pointer()
        .bg(match on {
            true => palette.accent,
            false => palette.strong,
        })
        .tooltip(move |_, cx| cx.new(|_| RailTip(tip.clone())).into())
        .child(
            div()
                .debug_selector(move || knob.clone())
                .absolute()
                .top(px(KNOB_ROOM))
                .left(px(match on {
                    true => SWITCH_WIDE - KNOB - KNOB_ROOM,
                    false => KNOB_ROOM,
                }))
                .size(px(KNOB))
                .rounded_full()
                .bg(gpui::white()),
        )
}

/// One item of a floating menu: its words, and its key at the right in the
/// code face (look.md: every item carries its key), the accent's fill under
/// the pointer; in red where it cannot be undone. The caller says what a
/// press does.
pub(crate) fn menu_row(
    selector: String,
    label: String,
    key: String,
    red: bool,
    palette: Palette,
    cx: &App,
) -> Stateful<Div> {
    div()
        .id(SharedString::from(selector.clone()))
        .debug_selector(move || selector.clone())
        .min_w(px(200.))
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .px(px(10.))
        .py(px(6.))
        .rounded(px(RADIUS_CONTROL))
        .text_size(rems(TYPE_LABEL))
        .text_color(match red {
            true => palette.warn,
            false => palette.text,
        })
        .whitespace_nowrap()
        .cursor_pointer()
        .group("item")
        .hover(|style| style.bg(palette.accent).text_color(palette.on_accent))
        .child(label)
        .child(
            div()
                .text_size(rems(CAPTION))
                .text_color(palette.faint)
                .group_hover("item", |style| style.text_color(palette.on_accent))
                .when_some(select::mono(cx), |el, mono| el.font_family(mono))
                .child(key),
        )
}

/// The rule between a menu's items and the one that cannot be undone.
pub(crate) fn menu_rule(palette: Palette) -> Div {
    div().h(px(1.)).mx(px(6.)).my(px(4.)).bg(palette.strong)
}

/// The key a group's ⋯ menu is kept open by, among the Agents view's
/// menus.
pub(crate) fn menu_key(group: &str) -> String {
    format!("group {group}")
}

/// A band's edge where its last act failed: red at half strength over the
/// raised ground (look.md's failure at the row).
pub(crate) fn failed_edge(palette: Palette) -> gpui::Rgba {
    mix(palette.warn, 0.55, palette.raised)
}

/// One item of a ⋯ menu: its selector's last word, its label, its key, and
/// whether a separator stands over it.
pub(crate) struct MenuItem {
    pub word: &'static str,
    pub label: String,
    pub key: String,
    pub separated: bool,
}

/// A ⋯ menu floating under its control (look.md's floating menu): each item
/// its label with its key at the right, the accent under the pointer, a
/// separator where an item has one. A press on an item calls `act` with its
/// word; a press outside shuts the menu and does nothing more; esc shuts it
/// too. Every page's ⋯ is this one, kept open in `providers_menu`.
pub(crate) fn menu_list(
    selector: String,
    items: Vec<MenuItem>,
    notch: f32,
    palette: Palette,
    cx: &mut Context<Footplate>,
    act: impl Fn(&mut Footplate, &'static str, &mut Context<Footplate>) + Clone + 'static,
) -> Div {
    let mono = select::mono(cx);
    let mut list = float_panel(format!("{selector} list"), notch, palette)
        .p_1()
        .flex()
        .flex_col()
        .on_mouse_down_out(cx.listener(|this, _: &MouseDownEvent, _, cx| {
            this.providers_menu = None;
            cx.stop_propagation();
            cx.notify();
        }));
    for item in items {
        if item.separated {
            list = list.child(div().h(px(1.)).mx(px(6.)).my(px(4.)).bg(palette.strong));
        }
        let item_selector = format!("{selector} {}", item.word);
        let word = item.word;
        let act = act.clone();
        list = list.child(
            div()
                .id(SharedString::from(item_selector.clone()))
                .debug_selector(move || item_selector.clone())
                .min_w(px(200.))
                .flex()
                .items_center()
                .justify_between()
                .gap_4()
                .px(px(10.))
                .py(px(6.))
                .rounded(px(RADIUS_CONTROL))
                .text_size(rems(TYPE_LABEL))
                .text_color(palette.text)
                .whitespace_nowrap()
                .cursor_pointer()
                .group("item")
                .hover(|style| style.bg(palette.accent).text_color(palette.on_accent))
                .child(item.label)
                .child(
                    div()
                        .text_size(rems(CAPTION))
                        .text_color(palette.faint)
                        .group_hover("item", |style| style.text_color(palette.on_accent))
                        .when_some(mono.clone(), |el, mono| el.font_family(mono))
                        .child(item.key),
                )
                .on_click(cx.listener(move |this, _, _, cx| act(this, word, cx))),
        );
    }
    list
}

/// A group's open ⋯ menu: Show its routes and Copy command, each with its
/// key at the right. A press outside it shuts it and does nothing more, as
/// the Providers bands' menus do; esc shuts it too.
fn group_menu(name: &str, notch: f32, palette: Palette, cx: &mut Context<Footplate>) -> Div {
    let items = menu_items()
        .into_iter()
        .map(|(word, label, key)| MenuItem {
            word,
            label: label.to_string(),
            key,
            separated: false,
        })
        .collect();
    let group = name.to_string();
    menu_list(
        format!("agents group {name} menu"),
        items,
        notch,
        palette,
        cx,
        move |this, word, cx| match word {
            "routes" => this.show_group_routes(&group, cx),
            _ => this.copy_group_command(&group, cx),
        },
    )
}

/// The popover of a refused act at its band (look.md's failure at the
/// row): where the band went back to, `heading`, in red, the yard's words
/// under it, and the fix its harness needs where it needs a sign-in or an
/// install, which takes that step as the Providers band does (or opens the
/// card that stands for it). `selector` is what its selectors stand under
/// (`<selector> why`, `<selector> fix`), and `notch` how far in from its
/// right edge its notch points at the control it hangs from.
pub(crate) fn why_panel(
    selector: String,
    heading: String,
    words: &str,
    fix: Option<(String, Next, String)>,
    notch: f32,
    palette: Palette,
    cx: &mut Context<Footplate>,
) -> Div {
    let fix = fix.map(|(kind, next, label)| {
        let fix_selector = format!("{selector} fix");
        let button = small_button(label, palette)
            .id(SharedString::from(fix_selector.clone()))
            .debug_selector(move || fix_selector.clone())
            .flex_none()
            .min_h(px(28.))
            .py_0()
            .text_size(rems(TYPE_META));
        match next.card {
            Some((bead, ask)) => button.on_click(cx.listener(move |this, _, _, cx| {
                this.next_act();
                this.open_card(bead.clone(), ask, cx)
            })),
            None => {
                let step = next.step;
                button.on_click(cx.listener(move |this, _, _, cx| {
                    this.next_act();
                    this.change(cx, |m| m.provider_step(&kind, step));
                }))
            }
        }
    });
    let words_selector = format!("{selector} why words");
    float_panel(format!("{selector} why"), notch, palette)
        .w(px(WHY_WIDE))
        .px(px(12.))
        .py(px(10.))
        .flex()
        .flex_col()
        .items_start()
        .gap(px(4.))
        .text_size(rems(TYPE_BODY))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_size(rems(TYPE_LABEL))
                .text_color(palette.warn)
                .child(heading),
        )
        .child(
            div()
                .debug_selector(move || words_selector.clone())
                .text_color(palette.text)
                .child(words.to_string()),
        )
        .children(fix.map(|button| div().pt(px(4.)).child(button)))
}

/// One link of a route's ladder: which link it is, the group in the green
/// of what works and its condition as typed, and what the yard does with it
/// now: a link whose group is paused stands dashed and quiet, one whose
/// provider is used up in the accent's outline.
fn rung(
    selector: String,
    rung: &Rung<'_>,
    state: &LinkState,
    mono: Option<&SharedString>,
    palette: Palette,
) -> Div {
    let words = state.words();
    let group = div()
        .flex_none()
        .w(rems(RUNG_GROUP))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(rems(TYPE_CODE))
        .when_some(mono.cloned(), |el, mono| el.font_family(mono))
        .text_color(match state {
            LinkState::UsedUp(_) => palette.text_accent,
            LinkState::Paused => palette.faint,
            LinkState::Open => palette.ok,
        })
        .child(shorten(rung.group, 28));
    let when_words = div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(rems(TYPE_CODE))
        .when_some(mono.cloned(), |el, mono| el.font_family(mono))
        .text_color(palette.faint)
        .child(rung.when.to_string());
    div()
        .debug_selector(move || selector.clone())
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(10.))
        .py(px(3.))
        .rounded_md()
        .border_1()
        .border_color(match state {
            LinkState::UsedUp(_) => palette.accent,
            LinkState::Open | LinkState::Paused => palette.strong,
        })
        .bg(palette.ground)
        .when(*state == LinkState::Paused, |el| el.border_dashed())
        .child(
            div()
                .flex_none()
                .w(rems(RUNG_KIND))
                .text_size(rems(CAPTION))
                .text_color(palette.faint)
                .child(rung.kind),
        )
        .child(group)
        .child(when_words)
        .children(words.map(|words| {
            div()
                .flex_none()
                .whitespace_nowrap()
                .text_size(rems(TYPE_META))
                .text_color(match state {
                    LinkState::UsedUp(_) => palette.text_accent,
                    _ => palette.faint,
                })
                .child(words)
        }))
}

/// A route as its band: what it takes, in the yard's words, with why the
/// route is there under it where the yard says; and its ladder, each link a
/// row joined to the next by a short rule.
fn route_band(
    route: &Route,
    groups: &[Group],
    providers: Option<&Providers>,
    status: Option<&ProviderStatus>,
    needing: &[Need<'_>],
    mono: Option<&SharedString>,
    palette: Palette,
) -> Div {
    let now = chrono::Local::now();
    let id = route.id.clone();
    let band = piece_band(
        Piece {
            selector: format!("agents route {id}"),
            name: &filters_words(route),
            width: None,
            lamp: None,
            under: Some(route.note.clone()).filter(|note| !note.is_empty()),
            tone: Tone::Plain,
            fields: Vec::new(),
            height: (ROUTE_FACE, ROUTE_PAD),
            right: Some(end_room()),
            edge: None,
        },
        mono,
        palette,
    );
    let mut rungs = div().flex().flex_col().pl(px(16.)).pr(px(12.)).pb(px(8.));
    let ladder = ladder(route);
    let last = ladder.len();
    for (at, row) in ladder.iter().enumerate() {
        let state = link_state(row.group, groups, providers, status, needing, &now);
        rungs = rungs.child(rung(
            format!("agents route {id} link {at}"),
            row,
            &state,
            mono,
            palette,
        ));
        if at + 1 < last {
            rungs = rungs.child(
                div()
                    .h(px(5.))
                    .ml(px(31.))
                    .border_l_1()
                    .border_color(palette.strong),
            );
        }
    }
    band.child(rungs)
}

/// The "Routing" entry: one stage's routes, the stage picked under the entry
/// in the list column (`picked`, else the first), under one line that names
/// the stage, counts its routes and says how a route is read; each route a
/// band with its ladder. The routes are the yard's own that name an agent
/// group, by stage in the order the flows serve their stages. Where the yard
/// has none, a line says so.
fn routing_page(
    body: Stateful<Div>,
    model: &Model,
    picked: Option<&str>,
    needing: &[Need<'_>],
    palette: Palette,
    cx: &mut Context<Footplate>,
) -> Stateful<Div> {
    let mono = select::mono(cx);
    let mut body = read_lines(
        body,
        "agents asking",
        model::ROUTES_TOO_OLD,
        Read {
            out: model.routes_asking(),
            read: model.routes().is_some(),
            notice: model.routes_notice(),
            unserved: model.routes_unserved(),
        },
        palette,
        0.,
    );
    let stages = routed(model);
    if model.routes().is_some() && stages.is_empty() {
        body = body.child(quiet("agents routes none", NO_ROUTES.to_string(), palette));
    }
    let shown = shown_stage(&stages, picked);
    let Some((stage, rows)) = stages.iter().find(|(stage, _)| Some(*stage) == shown) else {
        return body;
    };
    let groups = model.groups().unwrap_or_default();
    let head = div()
        .debug_selector({
            let selector = format!("agents page {stage}");
            move || selector.clone()
        })
        .flex()
        .items_baseline()
        .gap(px(10.))
        .child(
            div()
                .flex_none()
                .text_size(rems(TYPE_LABEL))
                .font_weight(FontWeight::SEMIBOLD)
                .when_some(mono.clone(), |el, mono| el.font_family(mono))
                .child(stage.to_string()),
        )
        .child(
            meta_line(stage_words(rows.len()), palette)
                .debug_selector(|| "agents routes read".to_string()),
        );
    body.child(
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(head.mb(px(4.)))
            .children(rows.iter().map(|route| {
                route_band(
                    route,
                    groups,
                    model.providers(),
                    model.provider_status(),
                    needing,
                    mono.as_ref(),
                    palette,
                )
            })),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{
        GroupConfig, LimitWindow, PausedGroup, ProviderKind, ProviderLimits, ProviderUse, RouteLink,
    };

    fn pairs(fields: &[Field]) -> Vec<(&'static str, &str)> {
        fields
            .iter()
            .map(|field| (field.label, field.value.as_str()))
            .collect()
    }

    fn group(name: &str, runner: &str, limit: i64) -> Group {
        Group {
            name: name.into(),
            runner: runner.into(),
            limit,
            ..Default::default()
        }
    }

    fn herdr(name: &str, kind: &str, model: &str, prompt: &str, limit: i64) -> Group {
        Group {
            config: GroupConfig {
                kind: kind.into(),
                model: model.into(),
                prompt: prompt.into(),
                login_for: String::new(),
            },
            ..group(name, "herdr", limit)
        }
    }

    fn route(id: &str, stage: &str, group: &str) -> Route {
        Route {
            id: id.into(),
            stage: stage.into(),
            group: group.into(),
            ..Default::default()
        }
    }

    fn link(name: &str, when: &str) -> RouteLink {
        RouteLink {
            name: name.into(),
            when: when.into(),
        }
    }

    fn providers() -> Providers {
        let used = |name: &str, model: &str, provider: &str| ProviderUse {
            name: name.into(),
            model: model.into(),
            provider: provider.into(),
            routed: true,
        };
        Providers {
            kinds: vec![
                ProviderKind {
                    kind: "claude".into(),
                    label: "Claude Code".into(),
                    in_use: true,
                    groups: vec![
                        used("builders", "opus", "claude"),
                        used("defaults", "", "claude"),
                    ],
                    crew: vec![used("yardmaster", "opus", "claude")],
                    ..Default::default()
                },
                ProviderKind {
                    kind: "codex".into(),
                    label: "Codex".into(),
                    in_use: true,
                    groups: vec![used("reviewers", "gpt-6", "codex")],
                    ..Default::default()
                },
            ],
            ..Default::default()
        }
    }

    #[test]
    fn the_view_has_three_entries_and_a_step_goes_to_the_next_or_the_previous_round_the_ends() {
        assert_eq!(
            AgentsEntry::ALL.map(AgentsEntry::name),
            ["Providers", "Agent groups", "Routing"]
        );
        assert_eq!(AgentsEntry::default(), AgentsEntry::Providers);
        let mut entry = AgentsEntry::Providers;
        let mut seen = Vec::new();
        for _ in 0..4 {
            entry = entry.next();
            seen.push(entry);
        }
        assert_eq!(
            seen,
            [
                AgentsEntry::Groups,
                AgentsEntry::Routing,
                AgentsEntry::Providers,
                AgentsEntry::Groups
            ]
        );
        // A step back undoes a step forward, from every entry.
        for entry in AgentsEntry::ALL {
            assert_eq!(entry.next().previous(), entry);
            assert_eq!(entry.previous().next(), entry);
        }
    }

    #[test]
    fn the_item_says_how_many_kinds_need_the_person_and_marks_it_for_a_live_yard_only() {
        assert_eq!(tip(true, 0), "Agents");
        assert_eq!(tip(true, 1), "Agents: 1 needs you");
        assert_eq!(tip(true, 3), "Agents: 3 need you");
        // A yard that is away says so, whatever it last read.
        assert_eq!(tip(false, 3), "the yard is away");
        assert!(marked(true, 1) && !marked(true, 0) && !marked(false, 2));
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

    #[test]
    fn the_list_counts_what_each_entry_holds_in_quiet_words() {
        assert_eq!(providers_count(0, 0), "none in use");
        assert_eq!(providers_count(5, 0), "5 in use");
        assert_eq!(providers_count(5, 1), "5 in use \u{b7} 1 needs you");
        assert_eq!(providers_count(2, 3), "2 in use \u{b7} 3 need you");
        assert_eq!(groups_count(0, 0), "none");
        assert_eq!(groups_count(1, 0), "1 group");
        assert_eq!(groups_count(12, 2), "12 groups \u{b7} 2 paused");
        assert_eq!(routes_count(0), "the yard default \u{b7} none");
        assert_eq!(routes_count(1), "the yard default \u{b7} 1 route");
        assert_eq!(routes_count(13), "the yard default \u{b7} 13 routes");
        assert_eq!(
            stage_words(5),
            "5 routes \u{b7} each read top to bottom: the first link that holds takes the bead"
        );
        assert!(stage_words(1).starts_with("1 route \u{b7} "));
    }

    /// An agent group is paused by its limit of 0 alone, remembered or not
    /// and whatever the status says, since a switch's pause remembers
    /// nothing and the status is read after the groups; another group where
    /// its limit is 0 with the limit it was paused from remembered, or the
    /// status names it.
    #[test]
    fn a_group_is_paused_by_its_remembered_limit_or_by_the_status() {
        let status = ProviderStatus {
            paused: vec![PausedGroup {
                group: "reviewers".into(),
                kind: "codex".into(),
            }],
            ..Default::default()
        };
        let paused_from = Group {
            paused_limit: Some(3),
            ..group("grok-workers", "herdr", 0)
        };
        assert!(group_paused(&paused_from, None));
        assert!(group_paused(&paused_from, Some(&status)));
        // A limit set to 0 by a switch, which the yard remembers nothing of,
        // with the status read or not yet.
        assert!(group_paused(&group("reviewers", "herdr", 0), Some(&status)));
        assert!(group_paused(&group("reviewers", "herdr", 0), None));
        // A limit above 0 is not paused, whatever was remembered, and
        // whatever a status read before a resume still says.
        assert!(!group_paused(
            &group("reviewers", "herdr", 1),
            Some(&status)
        ));
        // A person's group at 0 with nothing remembered is only a limit.
        assert!(!group_paused(&group("elders", "manual", 0), None));
        let running = Group {
            paused_limit: Some(3),
            ..group("builders", "herdr", 2)
        };
        assert!(!group_paused(&running, Some(&status)));
        // The Agent groups entry counts the groups an agent runs in alone:
        // a script's and a person's are none of its, paused or not.
        let groups = vec![
            group("reviewers", "herdr", 0),
            running,
            group("line-script", "exec", 1),
            Group {
                paused_limit: Some(2),
                ..group("elders", "manual", 0)
            },
        ];
        assert_eq!(agent_counts(&groups, Some(&status)), (2, 1));
        assert_eq!(agent_counts(&groups, None), (2, 1));
        assert!(agent_group(&groups[0]) && !agent_group(&groups[2]) && !agent_group(&groups[3]));
    }

    #[test]
    fn a_herdr_group_reads_its_harness_model_and_prompt() {
        let providers = providers();
        let mut builders = herdr("builders", "claude", "opus", "roles/builder.md", 3);
        let fields = group_fields(&builders, Some(&providers));
        assert_eq!(
            pairs(&fields),
            [
                ("Harness", "Claude Code"),
                ("Model", "opus"),
                ("Prompt", "builder.md"),
            ]
        );
        assert_eq!(fields[2].tooltip.as_deref(), Some("roles/builder.md"));
        // How many it runs at once is its switch's tooltip, no field of it.
        assert_eq!(switch_tip(&builders), "3 at once");
        // The login a group runs on is its edit's to show, not the band's.
        builders.config.login_for = "sam".into();
        assert_eq!(group_fields(&builders, None).len(), 3);
        // A kind the yard does not list is said as it is named.
        assert_eq!(group_fields(&builders, None)[0].value, "claude");
        // No model and no prompt are the harness's own and none.
        let bare = herdr("defaults", "", "", "", 1);
        let fields = group_fields(&bare, Some(&providers));
        assert_eq!(
            fields[0].value, "Claude Code",
            "the kind the yard lists it under"
        );
        assert_eq!(fields[1].value, DEFAULT_MODEL);
        assert_eq!(fields[2].value, "none");
        assert_eq!(fields[2].tooltip, None);
        // A herdr group the yard lists under no kind has its runner.
        assert_eq!(group_fields(&bare, None)[0].value, "herdr");
    }

    #[test]
    fn a_manual_group_reads_its_members_and_a_script_or_a_peer_only_its_runner() {
        let elders = Group {
            members: vec!["jo".into(), "sam".into()],
            ..group("elders", "manual", 5)
        };
        assert_eq!(
            pairs(&group_fields(&elders, None)),
            [("Harness", "manual"), ("Members", "jo, sam")]
        );
        // Anyone may move a bead of a manual group with no members.
        assert_eq!(group_fields(&group("anyone", "manual", 1), None).len(), 1);
        for runner in ["exec", "peer"] {
            assert_eq!(
                pairs(&group_fields(&group("line", runner, 1), None)),
                [("Harness", runner)]
            );
        }
    }

    /// A switch stands as the group reads, or as it was pulled while the
    /// yard has not answered; its tooltip says how many run at once, or
    /// will once it is on; and a refused pull says where it went back to.
    #[test]
    fn a_switch_stands_as_read_or_as_pulled_and_says_its_limit() {
        let running = group("builders", "herdr", 3);
        let paused = Group {
            paused_limit: Some(2),
            ..group("workers", "herdr", 0)
        };
        assert!(switch_on(&running, None, None));
        assert!(!switch_on(&paused, None, None));
        let pulled = ("builders".to_string(), false);
        assert!(!switch_on(&running, None, Some(&pulled)));
        // A pull of another group says nothing of this one.
        assert!(!switch_on(&paused, None, Some(&pulled)));
        assert_eq!(switch_tip(&running), "3 at once");
        assert_eq!(switch_tip(&paused), "paused \u{b7} 2 at once when on");
        assert_eq!(
            switch_tip(&group("keepers", "herdr", 0)),
            "paused \u{b7} 1 at once when on"
        );
        assert_eq!(
            went_back("kimi-builders", false),
            "kimi-builders went back to paused"
        );
        assert_eq!(went_back("builders", true), "builders went back to running");
        assert_eq!(group_command("reviewers"), "yardr group show reviewers");
        assert_eq!(
            group_command("a; rm -rf ~"),
            "yardr group show 'a; rm -rf ~'"
        );
        assert_eq!(group_command("x$(id)\n"), "yardr group show 'x$(id)\n'");
        assert_eq!(group_command("it's"), "yardr group show 'it'\\''s'");
        assert_eq!(group_command("-h"), "yardr group show '-h'");
        assert_eq!(
            group_command("a; rm -rf ~"),
            "yardr group show 'a; rm -rf ~'"
        );
        assert_eq!(group_command("x$(id)\n"), "yardr group show 'x$(id)\n'");
        assert_eq!(group_command("it's"), "yardr group show 'it'\\''s'");
        assert_eq!(group_command("-h"), "yardr group show '-h'");
    }

    /// A refused pull offers the step its group's harness needs first where
    /// that is a sign-in or an install, by the kind's label, and nothing
    /// where it needs neither.
    #[test]
    fn a_refused_pull_offers_the_sign_in_or_the_install_its_harness_needs() {
        let mut providers = providers();
        let codex = &mut providers.kinds[1];
        codex.installed = Some(true);
        codex.ways = vec!["ChatGPT".into()];
        let reviewers = herdr("reviewers", "codex", "gpt-6", "", 1);
        let fix = group_fix(&reviewers, Some(&providers), &[], None, &[]).unwrap();
        assert_eq!(
            (fix.0.as_str(), fix.1.step, fix.2.as_str()),
            (
                "codex",
                crate::model::ProviderStep::SignIn,
                "Sign in to Codex\u{2026}"
            )
        );
        // Not installed, with a file to fetch: Install.
        providers.kinds[1].installed = Some(false);
        providers.kinds[1].fetch = true;
        let fix = group_fix(&reviewers, Some(&providers), &[], None, &[]).unwrap();
        assert_eq!(fix.2, "Install Codex\u{2026}");
        // A group of the default kind is found by the kind that lists it.
        providers.kinds[0].installed = Some(true);
        providers.kinds[0].ways = vec!["Claude subscription".into()];
        let defaults = herdr("defaults", "", "", "", 1);
        let fix = group_fix(&defaults, Some(&providers), &[], None, &[]).unwrap();
        assert_eq!(fix.2, "Sign in to Claude Code\u{2026}");
        // Signed in: nothing to offer.
        providers.kinds[0].signed_in = "Claude subscription".into();
        assert_eq!(group_fix(&defaults, Some(&providers), &[], None, &[]), None);
        assert_eq!(group_fix(&defaults, None, &[], None, &[]), None);
    }

    /// Show its routes opens the stage of the first route that names the
    /// group, in the page's order, and the first stage where none does; the
    /// keys walk the bands and step past their ends.
    #[test]
    fn a_groups_routes_are_at_the_first_stage_naming_it_and_the_walk_goes_round() {
        let first = route("r-1", "alpha", "builders");
        let named = Route {
            otherwise: vec![link("workers", "")],
            ..route("r-2", "new", "builders")
        };
        let stages = vec![("alpha", vec![&first]), ("new", vec![&named])];
        assert_eq!(routes_stage(&stages, "workers"), Some("new"));
        assert_eq!(routes_stage(&stages, "builders"), Some("alpha"));
        assert_eq!(routes_stage(&stages, "nobody"), Some("alpha"));
        assert_eq!(routes_stage(&[], "nobody"), None);
        let names = ["a", "b", "c"];
        assert_eq!(walk(&names, None, 1), Some("a"));
        assert_eq!(walk(&names, None, -1), Some("c"));
        assert_eq!(walk(&names, Some("a"), 1), Some("b"));
        assert_eq!(walk(&names, Some("b"), -1), Some("a"));
        // Past either end the step is the view's: the next or the previous
        // entry.
        assert_eq!(walk(&names, Some("c"), 1), None);
        assert_eq!(walk(&names, Some("a"), -1), None);
        assert_eq!(walk(&names, Some("gone"), 1), Some("a"));
        assert_eq!(walk(&[], None, 1), None);
    }

    #[test]
    fn a_prompt_is_named_by_its_file_and_a_crew_member_by_its_harness_and_model() {
        assert_eq!(prompt_words("roles/builder.md"), "builder.md");
        assert_eq!(
            prompt_words("/home/jo/.yardr/roles/keepers.md"),
            "keepers.md"
        );
        assert_eq!(prompt_words("C:\\yardr\\roles\\jo.md"), "jo.md");
        assert_eq!(prompt_words("builder.md"), "builder.md");
        assert_eq!(prompt_words(""), "none");
        // The crew members, the kinds in the yard's order.
        let providers = providers();
        let listed = crew(&providers);
        assert_eq!(listed.len(), 1);
        assert_eq!(
            pairs(&crew_fields(&listed[0])),
            [("Harness", "Claude Code"), ("Model", "opus")]
        );
        let bare = Use {
            kind: &providers.kinds[1],
            name: "signalman",
            model: "",
        };
        assert_eq!(crew_fields(&bare)[1].value, DEFAULT_MODEL);
    }

    #[test]
    fn a_route_says_what_it_takes_in_the_yard_s_words_and_any_bead_where_it_sets_nothing() {
        let mut r = route("r-1", "new", "builders");
        assert_eq!(filters_words(&r), "any bead");
        r.bead_type = Some("task".into());
        r.label = Some("difficulty:3".into());
        assert_eq!(filters_words(&r), "type task \u{b7} label difficulty:3");
        r.and_labels = vec!["size:large".into()];
        assert_eq!(
            filters_words(&r),
            "type task \u{b7} labels difficulty:3, size:large"
        );
        r.bead_priority = Some(1);
        r.originator = Some("sam".into());
        assert_eq!(
            filters_words(&r),
            "type task \u{b7} labels difficulty:3, size:large \u{b7} beads P0-P1 \u{b7} originator sam"
        );
        // Any originator is every bead the route could see: said as none.
        r.originator = Some("any".into());
        assert_eq!(
            filters_words(&r),
            "type task \u{b7} labels difficulty:3, size:large \u{b7} beads P0-P1"
        );
        // The most urgent alone, and labels with no first one.
        let urgent = Route {
            bead_priority: Some(0),
            ..route("r-2", "new", "builders")
        };
        assert_eq!(filters_words(&urgent), "beads P0");
        let only_and = Route {
            and_labels: vec!["eyes".into()],
            ..route("r-3", "new", "builders")
        };
        assert_eq!(filters_words(&only_and), "label eyes");
        // Words the yard leaves empty set nothing.
        let empty = Route {
            bead_type: Some(String::new()),
            originator: Some(String::new()),
            ..route("r-4", "new", "builders")
        };
        assert_eq!(filters_words(&empty), "any bead");
    }

    /// A ladder is the first group and each of the others: the route's own
    /// `wait` ends it and is no row, and links after it are not tried.
    #[test]
    fn a_ladder_is_the_links_in_order_up_to_a_wait() {
        fn rungs(route: &Route) -> Vec<(&'static str, &str, &str)> {
            ladder(route)
                .into_iter()
                .map(|rung| (rung.kind, rung.group, rung.when))
                .collect()
        }
        let one = route("r-1", "new", "builders");
        assert_eq!(rungs(&one), [("first", "builders", "")]);
        let chain = Route {
            when: "Weekly<80".into(),
            otherwise: vec![link("opus-builders", "Weekly<target+10"), link("muse", "")],
            ..route("r-2", "new", "muse-wonder")
        };
        assert_eq!(
            rungs(&chain),
            [
                ("first", "muse-wonder", "Weekly<80"),
                ("else", "opus-builders", "Weekly<target+10"),
                ("else", "muse", ""),
            ]
        );
        // The yard's wait ends the chain; what stands after is never tried.
        let waits = Route {
            otherwise: vec![
                link("opus-builders", "5h<90"),
                link(WAIT, ""),
                link("never", ""),
            ],
            ..route("r-3", "new", "muse-wonder")
        };
        assert_eq!(
            rungs(&waits),
            [
                ("first", "muse-wonder", ""),
                ("else", "opus-builders", "5h<90"),
            ]
        );
    }

    #[test]
    fn the_defaults_stand_by_stage_in_the_flows_order_and_a_depot_s_own_route_is_left_out() {
        use crate::api::{Flow, FlowStage};
        let flow = |stages: &[&str]| Flow {
            name: "default".into(),
            stages: stages
                .iter()
                .map(|stage| FlowStage {
                    stage: stage.to_string(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        };
        let depots = vec![
            FlowDepot {
                name: "yardr".into(),
                flows: vec![flow(&["backlog", "new", "review"])],
                ..Default::default()
            },
            FlowDepot {
                name: "web".into(),
                flows: vec![flow(&["new", "draft", "review"])],
                ..Default::default()
            },
        ];
        // Each stage once, at its first place.
        assert_eq!(stage_order(&depots), ["backlog", "new", "review", "draft"]);
        let own = Route {
            depot: Some("web".into()),
            ..route("r-own", "new", "line-builder")
        };
        let routes = vec![
            route("r-1", "review", "reviewers"),
            route("r-2", "zebra", "builders"),
            route("r-3", "new", "builders"),
            own,
            route("r-4", "alpha", "builders"),
            route("r-5", "new", "opus-builders"),
            route("r-6", "draft", "builders"),
        ];
        let stages = by_stage(&routes, &stage_order(&depots));
        let shown: Vec<(&str, Vec<&str>)> = stages
            .iter()
            .map(|(stage, rows)| (*stage, rows.iter().map(|r| r.id.as_str()).collect()))
            .collect();
        // The flows' stages in their order, then the ones no flow has by
        // name; a stage's routes in the order the yard answered them, and
        // the depot's own route nowhere.
        assert_eq!(
            shown,
            [
                ("new", vec!["r-3", "r-5"]),
                ("review", vec!["r-1"]),
                ("draft", vec!["r-6"]),
                ("alpha", vec!["r-4"]),
                ("zebra", vec!["r-2"]),
            ]
        );
        // The page shows the stage picked, where the routes have it, and
        // the first where they do not.
        assert_eq!(shown_stage(&stages, Some("draft")), Some("draft"));
        assert_eq!(shown_stage(&stages, Some("gone")), Some("new"));
        assert_eq!(shown_stage(&stages, None), Some("new"));
        assert_eq!(shown_stage(&[], Some("new")), None);
        // No flows at all: every stage is by name.
        let stages = by_stage(&routes, &[]);
        assert_eq!(
            stages.iter().map(|(stage, _)| *stage).collect::<Vec<_>>(),
            ["alpha", "draft", "new", "review", "zebra"]
        );
    }

    /// A page's names stand whole in a column as wide as the longest needs,
    /// where the band leaves it the room; past that the column is the room
    /// and each name is cut to what it holds, so that no band wraps its
    /// fields under its name.
    #[test]
    fn the_name_column_holds_the_longest_name_where_the_band_has_the_room() {
        // A mono face's char is 0.6 of a rem: 13 chars at the name size.
        let short = fit_names(13, 0.6, 20.);
        assert_eq!(short.chars, 13);
        assert!((short.width - (17. / 16. + 0.25 + 13. * 0.6 * TYPE_LABEL)).abs() < 1e-4);
        // A long name in a narrow room: the room, and what it holds.
        let long = fit_names(34, 0.6, 10.);
        assert_eq!(long.width, 10.);
        assert_eq!(long.chars, 17, "{long:?}");
        // No room at all: the least column.
        assert_eq!(fit_names(34, 0.6, 2.).width, NAME_LEAST);
        // The room of a band in the pane a 1200 window leaves beside the
        // view's 220 list: enough for the 34-character name in the shot.
        let room = name_room((1200. - 64. - 220.) / 16.);
        assert!(room * 16. > 290. && room * 16. < 310., "{}", room * 16.);
        assert_eq!(fit_names(34, 0.62, room).chars, 34);
        // A pane twice as wide holds the longest name whole.
        assert_eq!(fit_names(34, 0.6, name_room(1900. / 16.)).chars, 34);
    }

    /// The Routing entry lists a route where a link of it names an agent
    /// group, or a group the yard's groups do not have: one whose every
    /// group is a script's or a person's is not the agents' to read, and a
    /// `wait` names no group.
    #[test]
    fn a_route_is_listed_where_a_link_names_an_agent_group() {
        let groups = vec![
            herdr("builders", "claude", "", "", 2),
            group("line-script", "exec", 1),
            group("elders", "manual", 1),
        ];
        let chain = |first: &str, others: &[&str]| Route {
            otherwise: others.iter().map(|name| link(name, "")).collect(),
            ..route("r", "new", first)
        };
        assert!(agent_route(&chain("builders", &[]), &groups));
        assert!(agent_route(&chain("elders", &["builders"]), &groups));
        assert!(!agent_route(&chain("line-script", &[]), &groups));
        assert!(!agent_route(
            &chain("elders", &["line-script", WAIT]),
            &groups
        ));
        // A group not read, or not yet: it may be an agent's.
        assert!(agent_route(&chain("ghost", &[]), &groups));
        assert!(agent_route(&chain("line-script", &[]), &[]));
    }

    /// A link is passed over where its group is paused, and where the
    /// provider its group burns has a window used up that counts for every
    /// model or for the group's own; the time is the window's reset.
    #[test]
    fn a_link_says_paused_or_used_up_until_the_time_from_what_the_yard_told() {
        let now = Utc::now();
        let resets = (now + chrono::TimeDelta::minutes(90)).to_rfc3339();
        let window = |model: &str| LimitWindow {
            label: "weekly".into(),
            model: model.into(),
            used_percent: Some(100.),
            resets_at: resets.clone(),
            ..Default::default()
        };
        let status = |model: &str| ProviderStatus {
            limits: vec![ProviderLimits {
                provider: "claude".into(),
                login: "ambient".into(),
                windows: vec![window(model)],
                ..Default::default()
            }],
            paused: vec![PausedGroup {
                group: "reviewers".into(),
                kind: "codex".into(),
            }],
            ..Default::default()
        };
        let groups = vec![
            herdr("builders", "claude", "opus", "", 2),
            herdr("defaults", "claude", "", "", 2),
            herdr("reviewers", "codex", "gpt-6", "", 0),
            herdr("lone", "claude", "opus", "", 2),
        ];
        let providers = providers();
        let state = |name: &str, status: &ProviderStatus| {
            let needing = needs(status);
            link_state(
                name,
                &groups,
                Some(&providers),
                Some(status),
                &needing,
                &now,
            )
        };
        let until = when(&resets, &now);
        assert!(!until.is_empty());
        // A window of every model: every group on the provider is passed.
        let all = status("");
        assert_eq!(state("builders", &all), LinkState::UsedUp(until.clone()));
        assert_eq!(state("defaults", &all), LinkState::UsedUp(until.clone()));
        assert_eq!(
            state("builders", &all).words(),
            Some(format!("used up until {until}"))
        );
        // A window of one model passes the groups on that model alone: a
        // group with no model of its own is not known to burn it.
        let fable = status("Fable");
        assert_eq!(state("builders", &fable), LinkState::Open);
        assert_eq!(state("defaults", &fable), LinkState::Open);
        let opus = status("OPUS");
        assert_eq!(state("builders", &opus), LinkState::UsedUp(until.clone()));
        // A paused group says so, whatever its provider has used.
        assert_eq!(state("reviewers", &all), LinkState::Paused);
        assert_eq!(
            state("reviewers", &all).words().as_deref(),
            Some("paused \u{b7} skipped")
        );
        // A group the yard has no record of, or lists under no kind, says
        // nothing.
        assert_eq!(state("ghost", &all), LinkState::Open);
        assert_eq!(state("lone", &all), LinkState::Open);
        assert_eq!(LinkState::Open.words(), None);
        assert_eq!(
            LinkState::UsedUp(String::new()).words().as_deref(),
            Some("used up")
        );
        // Without the yard's answers nothing is passed over but a paused
        // group the groups themselves say is.
        assert_eq!(
            link_state("builders", &groups, None, None, &[], &now),
            LinkState::Open
        );
    }

    /// What needs the person of a status, as the model decides it.
    fn needs(status: &ProviderStatus) -> Vec<Need<'_>> {
        let now = Utc::now();
        let mut needing = Vec::new();
        for limits in &status.limits {
            for window in &limits.windows {
                if window.used_percent.is_some_and(|used| used >= 100.) {
                    needing.push(Need::UsedUp {
                        provider: &limits.provider,
                        window: &window.label,
                        model: &window.model,
                        resets_at: &window.resets_at,
                    });
                }
            }
        }
        let _ = now;
        needing
    }
}
