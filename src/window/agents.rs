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
    AnyElement, App, Context, Div, Focusable, FontWeight, SharedString, Stateful, Window, div,
    font, prelude::*, px, rems,
};

use super::Footplate;
use super::chrome::row_shell;
use super::metrics::{RADIUS_CARD, RAIL_DOT, RAIL_LABEL, RAIL_TILE, ROW_LAMP, ledger_fits};
use super::providers::{
    ASKING, DEFAULT_MODEL, LAMP_GAP, Lamp, PANE_HEAD, Use, blocks, counted, crew, label, lamp,
    meta_line, pill, providers_available, quiet, tint, when,
};
use super::rail::RailTip;
use super::ui::shorten;
use crate::api::{FlowDepot, Group, ProviderStatus, Providers, Route, WAIT};
use crate::model::{self, Model, Need};
use crate::select;
use crate::theme::{Palette, TYPE_CODE, TYPE_LABEL, TYPE_META, TYPE_TITLE};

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

/// The room at a band's right end, in rems: the design's "…" and its widest
/// button (Resume), which the bead that edits a band puts there. A band that
/// only reads keeps it empty, so that one that edits lays out no other way.
const BAND_END: f32 = 6.;

/// A group's band, in pixels: its face at least this high, with this much
/// above and under its line (the design's 42 and 5: a band of 44 with its
/// edge, 49 a step with the gap under it).
const GROUP_FACE: f32 = 42.;
const GROUP_PAD: f32 = 5.;
const BANDS_GAP: f32 = 5.;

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
const COLUMNS: [(&str, f32, usize); 4] = [
    ("Harness", 5.375, 13),
    ("Model", 7.375, 15),
    ("Prompt", 8.8125, 18),
    ("At once", 2., 4),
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

/// Whether a group is paused: its limit is 0 and the yard remembers the
/// limit it was paused from (`yardr provider off`), or the status names it
/// among the groups that start agents at a limit of 0.
pub(crate) fn group_paused(group: &Group, status: Option<&ProviderStatus>) -> bool {
    (group.limit == 0 && group.paused_limit.is_some())
        || status.is_some_and(|status| status.paused.iter().any(|p| p.group == group.name))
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
/// members; and how many sessions it runs at once. A script or a peer has
/// its runner and its limit alone. Whose login a group runs on is its edit's
/// to show, not the band's.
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
    fields.push(Field::new("At once", group.limit.to_string()));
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
fn routed(model: &Model) -> Vec<(&str, Vec<&Route>)> {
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
    /// A piece that needs the person: the accent's tint over the raised
    /// ground, with the accent's bar at its left edge.
    Needs,
    /// A piece that is paused or off: the window's ground, its words quiet.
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
        Tone::Needs => shell.bg(tint(palette)).border_color(palette.line).child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left_0()
                .w(px(2.))
                .bg(palette.accent),
        ),
        Tone::Quiet => shell.border_color(palette.line),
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
        Tone::Plain | Tone::Needs => palette.text,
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
                        .text_color(match piece.tone {
                            Tone::Needs => palette.text_accent,
                            _ => palette.faint,
                        })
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
    band_shell(selector, piece.tone, palette).child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(BAND_GAP))
            .gap_y(px(4.))
            .pl(px(16.))
            .pr(px(12.))
            .py(px(pad))
            .min_h(px(least))
            .child(name_cell)
            .children(cells)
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
) -> Stateful<Div> {
    let mut body = body;
    if read.unserved {
        return body.child(quiet("agents too old", too_old.to_string(), palette));
    }
    if asking(read.out, read.read, read.notice.is_some()) {
        body = body.child(quiet(selector, ASKING.to_string(), palette));
    }
    if let Some(notice) = read.notice {
        body = body.child(quiet("agents notice", notice.to_string(), palette));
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
                        // A menu stands over its band: it goes with the entry.
                        this.providers_menu = None;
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
        let mut pills = Vec::new();
        match self.agents_entry {
            AgentsEntry::Providers => {
                if let Some(providers) = providers {
                    let in_use = blocks(providers).len();
                    pills.push(match in_use {
                        0 => pill(
                            "providers pill in use",
                            "none in use".to_string(),
                            false,
                            false,
                            palette,
                        ),
                        n => pill(
                            "providers pill in use",
                            format!("{n} in use"),
                            true,
                            false,
                            palette,
                        ),
                    });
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
            AgentsEntry::Groups => {
                if let Some(groups) = model.groups() {
                    let (agents, paused) = agent_counts(groups, status);
                    pills.push(pill(
                        "agents pill on",
                        format!("{} on", agents - paused),
                        true,
                        false,
                        palette,
                    ));
                    if paused > 0 {
                        pills.push(pill(
                            "agents pill paused",
                            format!("{paused} paused"),
                            false,
                            false,
                            palette,
                        ));
                    }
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
        // Each entry's body has an id of its own, so that a scroll in one is
        // not carried to the other.
        let body = div()
            .id(("agents pane", self.agents_entry as usize))
            .debug_selector(|| "agents pane".to_string())
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_y_scroll()
            .when(narrow, |el| el.px(px(14.)).py_4())
            .when(!narrow, |el| el.px_6().py_5())
            .flex()
            .flex_col()
            .gap_4();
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
                providers_available(
                    body,
                    model,
                    &needing,
                    providers,
                    status,
                    narrow,
                    self.providers_menu.as_deref(),
                    palette,
                    cx,
                )
            }
            AgentsEntry::Groups => groups_page(body, model, pane / rem, palette, cx),
            AgentsEntry::Routing => routing_page(
                body,
                model,
                self.agents_stage.as_deref(),
                &needing,
                palette,
                cx,
            ),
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
    }
}

/// The "Agent groups" entry: a band for each group an agent runs in, in the
/// store's order, then the crew members under a heading of their own, each
/// with its harness and its model. The names stand in one column as wide as
/// the longest needs, where the pane, `pane` rems wide, has the room. Where
/// the yard has neither, one quiet line says so.
fn groups_page(
    body: Stateful<Div>,
    model: &Model,
    pane: f32,
    palette: Palette,
    cx: &mut Context<Footplate>,
) -> Stateful<Div> {
    let mono = select::mono(cx);
    let providers = model.providers();
    let status = model.provider_status();
    let mut body = read_lines(
        body,
        "agents asking",
        model::GROUPS_TOO_OLD,
        Read {
            out: model.groups_asking(),
            read: model.groups().is_some(),
            notice: model.groups_notice(),
            unserved: model.groups_unserved(),
        },
        palette,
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
    let width = name_column(
        groups
            .iter()
            .map(|group| group.name.as_str())
            .chain(crew.iter().map(|used| used.name)),
        name_room(pane),
        mono.as_ref(),
        cx,
    );
    let bands = groups.iter().map(|group| {
        let paused = group_paused(group, status);
        piece_band(
            Piece {
                selector: format!("agents group {}", group.name),
                name: &group.name,
                width: Some(width),
                lamp: Some(match paused {
                    true => Lamp::Paused,
                    false => Lamp::Ok,
                }),
                under: paused.then(|| "paused".to_string()),
                tone: match paused {
                    true => Tone::Quiet,
                    false => Tone::Plain,
                },
                fields: group_fields(group, providers),
                height: (GROUP_FACE, GROUP_PAD),
                right: Some(end_room()),
            },
            mono.as_ref(),
            palette,
        )
    });
    body = body.child(
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(BANDS_GAP))
            .children(bands),
    );
    if !crew.is_empty() {
        body = body.child(heading(
            "agents crew".to_string(),
            CREW,
            counted(crew.len(), "member", "members"),
            palette,
        ));
        body = body.child(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .gap(px(BANDS_GAP))
                .children(crew.into_iter().map(|used| {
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
                        },
                        mono.as_ref(),
                        palette,
                    )
                })),
        );
    }
    body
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

    /// A group is paused where its limit is 0 with the limit it was paused
    /// from remembered, and where the status names it; a limit of 0 the yard
    /// remembers nothing of and the status does not name is only a limit.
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
        // The status names a group the yard remembers no limit of: a limit
        // set to 0 by hand.
        assert!(group_paused(&group("reviewers", "herdr", 0), Some(&status)));
        assert!(!group_paused(&group("reviewers", "herdr", 0), None));
        // A limit above 0 is not paused, whatever was remembered.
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
        assert_eq!(agent_counts(&groups, None), (2, 0));
        assert!(agent_group(&groups[0]) && !agent_group(&groups[2]) && !agent_group(&groups[3]));
    }

    #[test]
    fn a_herdr_group_reads_its_harness_model_prompt_and_limit() {
        let providers = providers();
        let mut builders = herdr("builders", "claude", "opus", "roles/builder.md", 3);
        let fields = group_fields(&builders, Some(&providers));
        assert_eq!(
            pairs(&fields),
            [
                ("Harness", "Claude Code"),
                ("Model", "opus"),
                ("Prompt", "builder.md"),
                ("At once", "3"),
            ]
        );
        assert_eq!(fields[2].tooltip.as_deref(), Some("roles/builder.md"));
        // The login a group runs on is its edit's to show, not the band's.
        builders.config.login_for = "sam".into();
        assert_eq!(group_fields(&builders, None).len(), 4);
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
            [
                ("Harness", "manual"),
                ("Members", "jo, sam"),
                ("At once", "5"),
            ]
        );
        // Anyone may move a bead of a manual group with no members.
        assert_eq!(group_fields(&group("anyone", "manual", 1), None).len(), 2);
        for runner in ["exec", "peer"] {
            assert_eq!(
                pairs(&group_fields(&group("line", runner, 1), None)),
                [("Harness", runner), ("At once", "1")]
            );
        }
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
        assert!(room * 16. > 300. && room * 16. < 310., "{}", room * 16.);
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
