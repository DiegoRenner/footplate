//! The Yard view's own: the entries its list column holds and which of
//! them a window lists, the head of the open yard over them, and the pages
//! that came from the settings, where a row changes with the open yard.
//! The view itself, its tile and the operator's three pages (Providers,
//! Agent groups and Routing) are [`super::agents`]'s.
//!
//! An entry is listed where at least one of its rows is drawn for the
//! window, by each row's own condition ([`listed`]): Connection for every
//! window, the yard away or not, the operator's three where the yard
//! answers and serves Providers to the window, Telemetry where it answers
//! and serves the telemetry calls to it, and Start at login for a yard of
//! this machine whose system has a service manager, the yard away or not.
//! The entry shown is the one picked while it is listed, else the first
//! listed ([`shown`]).

use gpui::{
    AnyElement, ClipboardItem, Context, Div, FontWeight, SharedString, Window, div, prelude::*, px,
    rems,
};
use gpui_kit::component::{
    Disableable as _, Selectable as _, Sizable as _,
    button::{Button, ButtonGroup},
};

use super::Footplate;
use super::metrics::{AGENTS_LIST, pane_width_at};
use super::providers::meta_line;
use super::state::SwitchFor;
use super::ui::{input as kit_input, kit_link};
use crate::api::{Address, Reach};
use crate::model::{self, Effect, Model};
use crate::select;
use crate::setup;
use crate::theme::{Palette, TYPE_LABEL, yard_color};

/// The open yard's dot in the view's head: the switcher's rows' size.
const YARD_DOT: f32 = 8.;

/// The view's entries: the operator's providers, groups and routes, then
/// what a yard's settings were on this machine. Which one shows is the
/// window's, kept while it runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum YardEntry {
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
    /// How the yard's agents work with its operator and the line they know
    /// about them, read and set through the yardr of the yard's home, with
    /// the Shell cards switch under them.
    AgentsYou,
    /// Where the yard's web view and its live pages are reached from this
    /// machine: kept in footplate's own file, but each the open yard's.
    Connection,
    /// The yard's opt-in telemetry switch, with the install id and the
    /// next payload where it is on.
    Telemetry,
    /// Whether the yard of this machine starts at login: its daemon's
    /// service and herdr's shared server's, written by the yardr of its
    /// home.
    StartAtLogin,
}

impl YardEntry {
    /// The entries in the order the list has them.
    pub const ALL: [YardEntry; 7] = [
        YardEntry::Providers,
        YardEntry::Groups,
        YardEntry::Routing,
        YardEntry::AgentsYou,
        YardEntry::Connection,
        YardEntry::Telemetry,
        YardEntry::StartAtLogin,
    ];

    /// The entry's name, as its row and its pane's head say it.
    pub fn name(self) -> &'static str {
        match self {
            YardEntry::Providers => "Providers",
            YardEntry::Groups => "Agent groups",
            YardEntry::Routing => "Routing",
            YardEntry::AgentsYou => "Agents & you",
            YardEntry::Connection => "Connection",
            YardEntry::Telemetry => "Telemetry",
            YardEntry::StartAtLogin => "Start at login",
        }
    }

    /// The word the debug selectors of the entry's row stand under.
    pub(crate) fn key(self) -> &'static str {
        match self {
            YardEntry::Providers => "providers",
            YardEntry::Groups => "groups",
            YardEntry::Routing => "routing",
            YardEntry::AgentsYou => "agents-you",
            YardEntry::Connection => "connection",
            YardEntry::Telemetry => "telemetry",
            YardEntry::StartAtLogin => "start-at-login",
        }
    }
}

/// What the entries' rows are drawn by: whether the yard answers now,
/// whether it serves Providers to this window (`Model::providers_offered`:
/// the window is the operator's and the yard has the call), and whether it
/// serves the telemetry calls to it (`Model::telemetry_offered`, which a
/// hosted yard does to no request down the link), and whether the yard is
/// one of this machine whose system the yardr of its home has not said
/// has no service manager (`Footplate::login_offered`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Facts {
    pub live: bool,
    pub providers: bool,
    pub telemetry: bool,
    pub login: bool,
}

/// The entries the window lists, in the list's order: each where at least
/// one of its rows is drawn for it, by that row's own condition.
pub(crate) fn listed(facts: Facts) -> Vec<YardEntry> {
    YardEntry::ALL
        .into_iter()
        .filter(|entry| match entry {
            // Each page is drawn from the yard's answers to the operator.
            YardEntry::Providers | YardEntry::Groups | YardEntry::Routing => {
                facts.live && facts.providers
            }
            // Agents & you is read through the yardr of the yard's home,
            // which needs no answer from the yard, or says in a sentence
            // where it is changed; the web view and the run base are drawn
            // for every window (of the one yard the environment names, each
            // as the line that says none is kept), and neither asks the yard.
            YardEntry::AgentsYou | YardEntry::Connection => true,
            // The switch is drawn from the yard's answer to the operator.
            YardEntry::Telemetry => facts.live && facts.telemetry,
            // The switch is drawn from the yardr of the yard's home, which
            // needs no answer from the yard: a stopped yard is started at
            // login as well as a running one.
            YardEntry::StartAtLogin => facts.login,
        })
        .collect()
}

/// The entry shown: the one `chosen` while it is listed, else the first
/// listed.
pub(crate) fn shown(chosen: YardEntry, listed: &[YardEntry]) -> YardEntry {
    match listed.contains(&chosen) {
        true => chosen,
        false => listed.first().copied().unwrap_or(chosen),
    }
}

/// The entry a step of `by` from `from` goes to among those listed, round
/// the ends; the first listed where `from` is not.
pub(crate) fn step(listed: &[YardEntry], from: YardEntry, by: isize) -> YardEntry {
    let Some(at) = listed.iter().position(|entry| *entry == from) else {
        return listed.first().copied().unwrap_or(from);
    };
    let count = listed.len() as isize;
    listed[(at as isize + by).rem_euclid(count) as usize]
}

/// Agents & you's count line: the style chosen, once yardr has said it,
/// and where the Shell cards switch stands, where its row is drawn; none
/// where neither is.
pub(crate) fn agents_you_count(style: Option<usize>, shell_cards: Option<bool>) -> Option<String> {
    let words: Vec<String> = (style.map(|at| setup::STYLES[at].1.to_string()))
        .into_iter()
        .chain(shell_cards.map(|on| match on {
            true => "shell cards on".to_string(),
            false => "shell cards off".to_string(),
        }))
        .collect();
    (!words.is_empty()).then(|| words.join(" \u{b7} "))
}

/// Telemetry's count line: where the switch stands, once the yard has said.
pub(crate) fn telemetry_count(state: Option<&str>) -> Option<String> {
    state.map(|state| match state {
        "on" => "on".to_string(),
        _ => "off".to_string(),
    })
}

/// Start at login's count line: where the switch stands, once yardr has
/// said.
pub(crate) fn start_at_login_count(on: Option<bool>) -> Option<String> {
    on.map(|on| match on {
        true => "on".to_string(),
        false => "off".to_string(),
    })
}

/// The words of the head the view's list column starts with: the open
/// yard's name as the switcher lists it, how it is reached where the
/// settings know (a yard the environment names is told whole in its name),
/// and, for a window that is not the operator's, that it is not. The
/// settings are across yards and have no such head, so it is what tells the
/// two sheets apart.
pub(crate) fn yard_head(name: String, reach: Option<String>, operator: bool) -> Vec<String> {
    std::iter::once(name)
        .chain(reach)
        .chain((!operator).then(|| "you are not its operator".to_string()))
        .collect()
}

/// A setting's name over the words that say what it does and its keys, as
/// the settings and the Yard view's moved pages draw it.
pub(crate) fn setting_head(name: String, keys: String, palette: Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(div().font_weight(FontWeight::SEMIBOLD).child(name))
        .child(div().text_sm().text_color(palette.faint).child(keys))
}

impl Footplate {
    /// Whether a yard is open in the window: it was read, or it is away
    /// (never reached, or gone since). The first run has none.
    pub(crate) fn yard_open(&self) -> bool {
        self.first_run.is_none() && (self.model.is_some() || self.down.is_some())
    }

    /// The entries the window lists now ([`listed`]).
    pub(crate) fn yard_entries(&self) -> Vec<YardEntry> {
        listed(Facts {
            live: self.down.is_none(),
            providers: self.model.as_ref().is_some_and(Model::providers_offered),
            telemetry: self.telemetry_offered(),
            login: self.login_offered(),
        })
    }

    /// The entry the view shows ([`shown`]): the one picked, or the first
    /// listed where that is not.
    pub(crate) fn yard_entry(&self) -> YardEntry {
        shown(self.agents_entry, &self.yard_entries())
    }

    /// Whether the Yard view shows Agents & you: what yardr is asked for,
    /// and what its keys and its confirm's esc answer to.
    pub(crate) fn agents_you_shown(&self) -> bool {
        self.agents_shown() && self.yard_entry() == YardEntry::AgentsYou
    }

    /// Agents & you's count line ([`agents_you_count`]): the style once
    /// yardr has said it, and the Shell cards switch where its row is drawn.
    pub(crate) fn agents_you_words(&self) -> Option<String> {
        let style = (self.operator_read && self.model.as_ref().is_some_and(Model::is_operator))
            .then_some(self.operator_style);
        agents_you_count(style, self.shell_cards_shown())
    }

    /// Asks yardr for Agents & you as the entry comes to show, whatever
    /// brought it there (a press, a key, the yard going away and the entry
    /// falling to it): called as each frame starts. A read that failed is
    /// not made again until "try again" asks for it.
    pub(crate) fn sync_operator(&mut self, cx: &mut Context<Self>) {
        if self.operator_said.is_none() && !self.operator_read && self.operator_busy.is_none() {
            self.read_operator(cx);
        }
    }

    /// Telemetry's count line ([`telemetry_count`]).
    pub(crate) fn telemetry_words(&self) -> Option<String> {
        let preview = self.model.as_ref().and_then(Model::telemetry_preview);
        telemetry_count(preview.map(|preview| preview.telemetry.as_str()))
    }

    /// Whether the Yard view lists Start at login: the open yard is one of
    /// this machine (never on Windows, which has none), and the yardr of its
    /// home has not said its system has no service manager to write to.
    /// While that yardr is still read, or could not be, the entry stands
    /// with what the read came to.
    pub(crate) fn login_offered(&self) -> bool {
        matches!(self.switch_for(), SwitchFor::Near(_))
            && self
                .switch_status
                .as_ref()
                .is_none_or(|status| status.daemon_service().supported)
    }

    /// Start at login's count line ([`start_at_login_count`]).
    pub(crate) fn start_at_login_words(&self) -> Option<String> {
        start_at_login_count((self.switch_status.as_ref()).map(|status| status.starts_at_login()))
    }

    /// Asks whether the yard's web view answers as Telemetry comes to show,
    /// whatever brought it there: its read-only sentence carries Open where
    /// the view answers. Called as each frame starts; the probe asks once
    /// for a yard and address.
    pub(crate) fn sync_telemetry(&mut self, cx: &mut Context<Self>) {
        if self.agents_shown() && self.yard_entry() == YardEntry::Telemetry {
            self.view_probe(cx);
        }
    }

    /// The head of the open yard, at the top of the view's list column: a
    /// dot in the yard's colour, as the chip and the switcher's rows have
    /// it, its name, then under it in quiet words how it is reached and
    /// whether the window is not its operator ([`yard_head`]). It holds no
    /// control: it says which yard the entries below are about.
    pub(crate) fn yard_head(&self, model: Option<&Model>, palette: Palette) -> Div {
        let reach = match self.env.yard {
            Some(_) => None,
            None => self.settings.yard(&self.yard).map(Footplate::yard_reach),
        };
        // Before the yard has said who its operator is (a yard away since the
        // window opened), the head does not say the window is not it.
        let operator = model.is_none_or(Model::is_operator);
        let mut words = yard_head(self.which_yard_short(), reach, operator).into_iter();
        let name = words.next().unwrap_or_default();
        // Each line is a row behind a box of the dot's width, so that the
        // dot is centred on the name's line and the lines under it start
        // where the name does.
        let row = |mark: Option<Div>| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_none().size(px(YARD_DOT)).children(mark))
        };
        let dot = div()
            .debug_selector(|| "yard head dot".to_string())
            .size(px(YARD_DOT))
            .rounded_full()
            .bg(yard_color(&self.yard, palette.dark));
        div()
            .debug_selector(|| "yard head".to_string())
            .flex_none()
            .px_3()
            .py_2p5()
            .border_b_1()
            .border_color(palette.line)
            .flex()
            .flex_col()
            .child(
                row(Some(dot)).child(
                    div()
                        .debug_selector(|| "yard head name".to_string())
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .truncate()
                        .text_size(rems(TYPE_LABEL))
                        .font_weight(FontWeight::MEDIUM)
                        .child(name),
                ),
            )
            .children(words.enumerate().map(|(n, line)| {
                row(None).child(
                    meta_line(line, palette)
                        .debug_selector(move || format!("yard head line {n}"))
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .truncate(),
                )
            }))
    }

    /// The Yard view where the list and the conversation stand: its own
    /// list column, at its width, and the chosen entry's pane beside it.
    pub(crate) fn yard_view(
        &self,
        model: Option<&Model>,
        palette: Palette,
        top: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let rem = f32::from(window.rem_size());
        let entries = self.agents_list(model, palette, cx);
        vec![
            self.column_sized(AGENTS_LIST, entries, palette, top, window, cx)
                .into_any_element(),
            self.talk_agents(
                model,
                pane_width_at(AGENTS_LIST, window.viewport_size().width, rem),
                rem,
                palette,
                cx,
            )
            .into_any_element(),
        ]
    }

    /// Agents & you's page: how the yard's agents work with its operator,
    /// and the line they know about them, as the settings drew them, with
    /// the Shell cards row under them. A yard of this machine is read and
    /// set through the yardr of its home; one at an address keeps its
    /// operator's settings where it runs, and the page says whose they are,
    /// read-only, and where they are changed. The pane's head names the
    /// entry, so the section's own name line is gone; its help line stays.
    pub(crate) fn agents_you_page(&self, palette: Palette, cx: &mut Context<Self>) -> Vec<Div> {
        let help = "how this yard's agents work with you, and the line they know about you";
        let quiet = |words: String| div().text_sm().text_color(palette.faint).child(words);
        let switch_for = self.switch_for();
        let operator = self.model.as_ref().is_some_and(Model::is_operator);
        // The Shell cards switch stands under the page's own rows, for the
        // operator's window: it turns on a yard of this machine, and a yard
        // at an address says where it stands. An entry that names no yard
        // home changes nothing.
        let shell_cards = match &switch_for {
            SwitchFor::Near(_) => self.shell_cards_row(true, palette, cx),
            SwitchFor::Far => self.shell_cards_row(false, palette, cx),
            SwitchFor::NoHome => None,
        };
        let section = div().flex().flex_col().gap_1();
        let read_only = |section: Div| {
            section.child(quiet(help.to_string())).child(
                div()
                    .debug_selector(|| "agents read only".to_string())
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(format!("Set by the operator on {}.", self.yard))
                    .child(quiet(
                        "They are changed on that machine, with yardr settings set.".to_string(),
                    )),
            )
        };
        let section = match switch_for {
            SwitchFor::Far => read_only(section),
            SwitchFor::Near(_) if !operator => read_only(section),
            SwitchFor::NoHome => section.child(quiet(
                "this entry names no yard home: nothing is read or changed".to_string(),
            )),
            SwitchFor::Near(_) if !self.operator_read => {
                let mut section = section.child(quiet(help.to_string()));
                // What a read came to instead of the yard's own, or why
                // yardr is not there to run: either is tried again.
                let said = match (&self.operator_said, &self.switch_note) {
                    (Some(said), _) => Some(said),
                    (None, Some(note)) if self.switch_program.is_none() && !self.switch_reading => {
                        Some(note)
                    }
                    (None, _) => None,
                };
                match said {
                    Some(said) => {
                        section = section
                            .child(
                                div()
                                    .debug_selector(|| "agents said".to_string())
                                    .child(said.clone()),
                            )
                            .child(
                                div().flex().child(
                                    Button::new("agents again")
                                        .outline()
                                        .label("try again")
                                        .debug_selector(|| "agents again".to_string())
                                        .on_click(
                                            cx.listener(|this, _, _, cx| this.operator_retry(cx)),
                                        ),
                                ),
                            );
                    }
                    None => {
                        section = section.child(
                            quiet("asking yardr how agents work with you…".to_string())
                                .debug_selector(|| "agents asking".to_string()),
                        );
                    }
                }
                section
            }
            SwitchFor::Near(_) => {
                let chosen = self.operator_style;
                let busy = self.operator_busy.is_some();
                let mut section =
                    section
                        .child(quiet(help.to_string()))
                        .child(
                            div().flex().child(
                                ButtonGroup::new("agents style")
                                    .outline()
                                    .small()
                                    .children(setup::STYLES.iter().enumerate().map(
                                        |(at, (key, _, _))| {
                                            let name = setup::style_name(at);
                                            Button::new(SharedString::from(format!(
                                                "agents style {key}"
                                            )))
                                            .label(name)
                                            .selected(at == chosen)
                                            .tab_stop(false)
                                            .debug_selector(move || format!("agents style {key}"))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.operator_style = at;
                                                cx.notify();
                                            }))
                                        },
                                    ))
                                    .when(busy, |el| el.opacity(0.5)),
                            ),
                        )
                        .child(quiet(setup::STYLES[chosen].2.to_string()))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(div().w(rems(6.)).flex_none().child("about you"))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .max_w(rems(28.))
                                        .debug_selector(|| "agents about".to_string())
                                        .child(kit_input(&self.operator_about)),
                                ),
                        )
                        .child(
                            div().flex().flex_wrap().items_center().gap_2().child(
                                Button::new("agents save")
                                    .outline()
                                    .label("save (enter)")
                                    .debug_selector(|| "agents save".to_string())
                                    .disabled(busy)
                                    .on_click(cx.listener(|this, _, _, cx| this.save_operator(cx))),
                            ),
                        );
                if let Some(said) = &self.operator_said {
                    section = section.child(
                        div()
                            .debug_selector(|| "agents said".to_string())
                            .child(said.clone()),
                    );
                }
                section
            }
        };
        vec![section.children(shell_cards)]
    }

    /// Telemetry's page: the yard's switch, as the settings drew it.
    pub(crate) fn telemetry_page(&self, palette: Palette, cx: &mut Context<Self>) -> Vec<Div> {
        let setting = |name: String, keys: String| setting_head(name, keys, palette);
        vec![self.telemetry_setting(setting, palette, cx)]
    }

    /// Start at login's page: the switch, its help line and its faint note,
    /// as the open yard's card in the settings drew them.
    pub(crate) fn start_at_login_page(&self, palette: Palette, cx: &mut Context<Self>) -> Vec<Div> {
        vec![self.login_card(palette, cx)]
    }

    /// Connection's page: the yard's web view and its run base, as the
    /// settings drew them.
    pub(crate) fn connection_page(&self, palette: Palette, cx: &mut Context<Self>) -> Vec<Div> {
        vec![
            self.view_setting(palette, cx),
            self.run_setting(palette, cx),
        ]
    }

    /// The shown yard's web view, on the Yard view's Connection: the field its base
    /// address is typed in, the address in effect under it, what keeps
    /// it, and what a typed one that is none says. A yard reached by
    /// pairing opens its pages once this names the address that yard's
    /// view is reached by. Of the one yard the environment names no
    /// address is kept.
    pub(crate) fn view_setting(&self, palette: Palette, cx: &mut Context<Self>) -> Div {
        let Some(entry) = self.settings.yard(&self.yard).cloned() else {
            return setting_head("web view".to_string(), String::new(), palette).child(
                div()
                    .text_sm()
                    .text_color(palette.faint)
                    .child("FOOTPLATE_YARD is set, and this window is of the one yard it names: its web view is not kept"),
            );
        };
        let help = match entry.usual_view(&self.env.socket) {
            Some(_) => "Where a note's pages open. Default: the usual address.",
            None => {
                "Where a note's pages open. A yard behind the edge takes its browser address, https://<edge>/y/<name>/. Empty means no web view."
            }
        };
        let overridden = !entry.web_view.trim().is_empty();
        let effect = match entry.view(&self.env.socket) {
            Some(base) => format!("in effect: {base}"),
            None => "in effect: no web view".to_string(),
        };
        let effect = match overridden {
            true => effect,
            false => format!("{effect} · default"),
        };
        let mut section = setting_head(
            format!("web view of {}", entry.name),
            help.to_string(),
            palette,
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().w(rems(4.)).flex_none().child("address"))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .max_w(rems(28.))
                        .debug_selector(|| "view address".to_string())
                        .child(kit_input(&self.view)),
                ),
        )
        .child(
            div()
                .debug_selector(|| "view effect".to_string())
                .text_sm()
                .text_color(palette.faint)
                .child(effect),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    Button::new("view save")
                        .outline()
                        .label("save (enter)")
                        .debug_selector(|| "view save".to_string())
                        .on_click(cx.listener(|this, _, window, cx| this.submit_view(window, cx))),
                )
                .when_some(overridden.then_some(()), |el, _| {
                    el.child(
                        kit_link("view reset".to_string(), "reset").on_click(
                            cx.listener(|this, _, window, cx| this.usual_view(window, cx)),
                        ),
                    )
                }),
        );
        if let Some(said) = &self.view_said {
            section = section.child(
                div()
                    .debug_selector(|| "view said".to_string())
                    .child(said.clone()),
            );
        }
        section
    }

    /// The shown yard's run base, on the Yard view's Connection: the field it is
    /// typed in, the address in effect under it, what keeps it, and what
    /// a typed one that is none says. Of the one yard the environment
    /// names none is kept.
    pub(crate) fn run_setting(&self, palette: Palette, cx: &mut Context<Self>) -> Div {
        let Some(entry) = self.settings.yard(&self.yard).cloned() else {
            return setting_head("run base".to_string(), String::new(), palette).child(
                div()
                    .text_sm()
                    .text_color(palette.faint)
                    .child("FOOTPLATE_YARD is set, and this window is of the one yard it names: its run base is not kept"),
            );
        };
        let overridden = !entry.run_base.trim().is_empty();
        let usual = self.run_usual();
        let base = match overridden {
            true => entry.run_base.trim().to_string(),
            false => usual,
        };
        let effect = match base.is_empty() {
            true => "in effect: no run base".to_string(),
            false => format!("in effect: {base}"),
        };
        let effect = match overridden {
            true => effect,
            false => format!("{effect} · default"),
        };
        let mut section = setting_head(
            format!("run base of {}", entry.name),
            "Where a note's live pages run. Default: the web view's host.".to_string(),
            palette,
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().w(rems(4.)).flex_none().child("address"))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .max_w(rems(28.))
                        .debug_selector(|| "run address".to_string())
                        .child(kit_input(&self.run)),
                ),
        )
        .child(
            div()
                .debug_selector(|| "run effect".to_string())
                .text_sm()
                .text_color(palette.faint)
                .child(effect),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    Button::new("run save")
                        .outline()
                        .label("save (enter)")
                        .debug_selector(|| "run save".to_string())
                        .on_click(cx.listener(|this, _, window, cx| this.submit_run(window, cx))),
                )
                .when_some(overridden.then_some(()), |el, _| {
                    el.child(
                        kit_link("run reset".to_string(), "reset").on_click(
                            cx.listener(|this, _, window, cx| this.usual_run(window, cx)),
                        ),
                    )
                }),
        );
        if let Some(said) = &self.run_said {
            section = section.child(
                div()
                    .debug_selector(|| "run said".to_string())
                    .child(said.clone()),
            );
        }
        section
    }

    /// Whether the Yard view lists Telemetry: the window runs as the shown
    /// yard's operator, and the yard serves the calls to such a window.
    pub(crate) fn telemetry_offered(&self) -> bool {
        self.model
            .as_ref()
            .is_some_and(|model| model.telemetry_offered())
    }

    /// The yard's telemetry page in its web view, where the view answers:
    /// what the read-only sentence's Open takes to the browser. None
    /// where the yard has no view, or it does not answer.
    fn telemetry_page_url(&self) -> Option<String> {
        // The probe answered at this address, so it parses: the same
        // reading, not another.
        match (self.view_base(), self.view_up_now()) {
            (Some(base), Some(Reach::Up)) => Some(
                Address::parse_view(&base)
                    .expect("the web view answered at this address")
                    .telemetry_url(),
            ),
            _ => None,
        }
    }

    /// The yard's telemetry switch on the Yard view's Telemetry, for the operator's
    /// window alone on a yard that serves the calls. Off: the consent
    /// words and Turn on; on: the install id with the pseudonymous
    /// sentence and a copy of it, the next payload as the yard returns
    /// it, and Turn off. Nothing turns on without the press. Where the
    /// yard refused the change from where the window reaches it, the
    /// state, the id and the payload stand read-only, with the yard's
    /// web view to change the switch in. Where the preview could not be
    /// read, why, with try again.
    pub(crate) fn telemetry_setting(
        &self,
        setting: impl Fn(String, String) -> Div,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut section = setting(
            format!("telemetry of {}", self.yard),
            "the yard's opt-in telemetry switch".to_string(),
        );
        let Some(model) = self.model.as_ref() else {
            return section.child(
                div()
                    .text_sm()
                    .text_color(palette.faint)
                    .child("the yard is not open yet"),
            );
        };
        let Some(preview) = model.telemetry_preview() else {
            let said = model
                .telemetry_notice()
                .unwrap_or("reading the telemetry switch…");
            return section
                .child(
                    div()
                        .debug_selector(|| "telemetry notice".to_string())
                        .child(said.to_string()),
                )
                .child(
                    div().flex().child(
                        Button::new("telemetry again")
                            .outline()
                            .label("try again")
                            .debug_selector(|| "telemetry again".to_string())
                            .on_click(cx.listener(|this, _, _, cx| this.telemetry_retry(cx))),
                    ),
                );
        };
        let on = preview.telemetry == "on";
        section = section.child(
            div()
                .debug_selector(|| "telemetry state".to_string())
                .when(!on, |el| el.text_color(palette.faint))
                .child(model::telemetry_state(preview)),
        );
        // The consent words the switch is turned on under, as every
        // surface shares them.
        section = section.child(
            div()
                .debug_selector(|| "telemetry consent".to_string())
                .flex()
                .flex_col()
                .gap_2()
                .child(model::TELEMETRY_QUESTIONS.to_string())
                .child(model::TELEMETRY_PROFILE.to_string())
                .child(model::TELEMETRY_ID_SENTENCE.to_string()),
        );
        if on {
            if !preview.install_id.is_empty() {
                let copied = self.telemetry_copied.as_deref() == Some(preview.install_id.as_str());
                section = section.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(div().text_color(palette.faint).child("install id"))
                        .child(
                            div()
                                .debug_selector(|| "telemetry id".to_string())
                                .child(preview.install_id.clone()),
                        )
                        .child(
                            Button::new("telemetry copy")
                                .outline()
                                .label(match copied {
                                    true => "copied".to_string(),
                                    false => "copy".to_string(),
                                })
                                .debug_selector(|| "telemetry copy".to_string())
                                .on_click(cx.listener(|this, _, _, cx| this.telemetry_copy(cx))),
                        ),
                );
            }
            section = section.child(div().debug_selector(|| "telemetry next".to_string()).child(
                format!("next request: {}", model::telemetry_next_request(preview)),
            ));
            match model::telemetry_payload(preview) {
                Some(payload) => {
                    section = section.child(
                        div()
                            .debug_selector(|| "telemetry payload".to_string())
                            .child(select::text(
                                select::key(("telemetry", "payload", &payload)),
                                super::ask::fenced(&payload),
                                &self.selection,
                            )),
                    );
                }
                None => {
                    section = section.child(
                        div()
                            .debug_selector(|| "telemetry no batch".to_string())
                            .child(model::telemetry_no_batch(&preview.no_batch)),
                    );
                }
            }
            section = section.child(
                div()
                    .debug_selector(|| "telemetry deletion".to_string())
                    .child(model::TELEMETRY_DELETION.to_string()),
            );
        }
        // The switch's buttons, or what its change is underway as, or
        // the read-only sentence where the yard refused the change.
        match (model.telemetry_read_only(), self.telemetry_busy) {
            (true, _) => {
                let mut row = div().flex().flex_wrap().items_center().gap_2().child(
                    div()
                        .debug_selector(|| "telemetry read only".to_string())
                        .child(model::TELEMETRY_READ_ONLY.to_string()),
                );
                if let Some(url) = self.telemetry_page_url() {
                    let open = self.means.open.clone();
                    row = row.child(
                        kit_link("telemetry open".to_string(), "Open")
                            .on_click(move |_, _, cx| (open)(&url, cx)),
                    );
                }
                section = section.child(row);
            }
            (false, Some(turning)) => {
                section = section.child(
                    div()
                        .debug_selector(|| "telemetry busy".to_string())
                        .text_sm()
                        .text_color(palette.faint)
                        .child(match turning {
                            true => "Turning on…",
                            false => "Turning off…",
                        }),
                );
            }
            (false, None) => {
                let (id, label, turns) = match on {
                    true => ("telemetry off", "Turn off", false),
                    false => ("telemetry on", "Turn on", true),
                };
                section = section.child(
                    div().flex().child(
                        Button::new(id)
                            .outline()
                            .label(label.to_string())
                            .debug_selector(move || id.to_string())
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.telemetry_turn(turns, cx)),
                            ),
                    ),
                );
            }
        }
        if let Some(said) = &self.telemetry_said {
            section = section.child(
                div()
                    .debug_selector(|| "telemetry said".to_string())
                    .text_color(palette.warn)
                    .child(said.clone()),
            );
        }
        section
    }

    /// Turns the yard's telemetry on or off, as the entry's button
    /// names: the call is made only from this press, never on a read.
    /// Answered, the preview is read again for what changed; refused,
    /// the entry stands read-only where the yard takes no change from
    /// here, hides where both calls are refused down the link, and
    /// otherwise says the refusal of the press. Nothing underway is
    /// started twice, and a refused change is never made again by
    /// another path.
    pub(crate) fn telemetry_turn(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.telemetry_busy.is_some() || !self.telemetry_offered() {
            return;
        }
        if self
            .model
            .as_ref()
            .is_some_and(|model| model.telemetry_read_only())
        {
            return;
        }
        self.telemetry_busy = Some(on);
        self.telemetry_said = None;
        cx.notify();
        self.ask(
            cx,
            move |client, me| client.telemetry_set(on, me),
            move |this, changed, cx| {
                this.telemetry_busy = None;
                match changed {
                    Ok(_) => {
                        this.telemetry_said = None;
                        this.run(vec![Effect::Telemetry], cx);
                    }
                    Err(err) => {
                        let handled = this
                            .model
                            .as_mut()
                            .is_some_and(|model| model.telemetry_set_refused(&err));
                        if handled {
                            this.telemetry_said = None;
                            // Read-only wants the web view's probe for
                            // its Open: asked now that the sentence
                            // stands.
                            if this.telemetry_offered() {
                                this.view_probe(cx);
                            }
                        } else {
                            this.telemetry_said = Some(err.to_string());
                        }
                        cx.notify();
                    }
                }
            },
        );
    }

    /// Copies the install id to the clipboard: the button reads copied
    /// while the id stands. Nothing where no preview is read.
    pub(crate) fn telemetry_copy(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self
            .model
            .as_ref()
            .and_then(|model| model.telemetry_preview())
            .map(|preview| preview.install_id.clone())
        else {
            return;
        };
        if id.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(id.clone()));
        self.telemetry_copied = Some(id);
        cx.notify();
    }

    /// Tries the preview again, after it could not be read.
    pub(crate) fn telemetry_retry(&mut self, cx: &mut Context<Self>) {
        if !self.telemetry_offered() {
            return;
        }
        self.run(vec![Effect::Telemetry], cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings;

    #[test]
    fn the_view_has_seven_entries_and_a_step_goes_round_the_ones_listed() {
        assert_eq!(
            YardEntry::ALL.map(YardEntry::name),
            [
                "Providers",
                "Agent groups",
                "Routing",
                "Agents & you",
                "Connection",
                "Telemetry",
                "Start at login"
            ]
        );
        assert_eq!(YardEntry::default(), YardEntry::Providers);
        let all = YardEntry::ALL;
        let mut entry = YardEntry::Providers;
        let mut seen = Vec::new();
        for _ in 0..8 {
            entry = step(&all, entry, 1);
            seen.push(entry);
        }
        assert_eq!(
            seen,
            [
                YardEntry::Groups,
                YardEntry::Routing,
                YardEntry::AgentsYou,
                YardEntry::Connection,
                YardEntry::Telemetry,
                YardEntry::StartAtLogin,
                YardEntry::Providers,
                YardEntry::Groups
            ]
        );
        // A step back undoes a step forward, from every entry.
        for entry in all {
            assert_eq!(step(&all, step(&all, entry, 1), -1), entry);
            assert_eq!(step(&all, step(&all, entry, -1), 1), entry);
        }
        // A list of one stays where it is, and a step from an entry the
        // list has not goes to its first.
        let one = [YardEntry::Connection];
        assert_eq!(step(&one, YardEntry::Connection, 1), YardEntry::Connection);
        assert_eq!(step(&one, YardEntry::Connection, -1), YardEntry::Connection);
        assert_eq!(step(&one, YardEntry::Routing, 1), YardEntry::Connection);
    }

    /// An entry is listed where one of its rows is drawn for the window:
    /// the operator's three where the yard answers and serves Providers to
    /// it, Agents & you and Connection for every window, the yard away or
    /// not, Telemetry where the yard answers and serves its calls to the
    /// window, and Start at login for a yard of this machine with a service
    /// manager, the yard away or not. Read from the rows' conditions, not
    /// from a table of windows.
    #[test]
    fn an_entry_is_listed_where_one_of_its_rows_is_drawn_for_the_window() {
        use YardEntry::{
            AgentsYou, Connection, Groups, Providers, Routing, StartAtLogin, Telemetry,
        };
        let facts = |live, providers, telemetry| Facts {
            live,
            providers,
            telemetry,
            login: false,
        };
        let near = |live, providers, telemetry| Facts {
            login: true,
            ..facts(live, providers, telemetry)
        };
        // An operator on a yard that serves Providers and Telemetry, and
        // answers.
        assert_eq!(
            listed(facts(true, true, true)),
            [Providers, Groups, Routing, AgentsYou, Connection, Telemetry]
        );
        // An operator on a yard from before Providers and Telemetry: their
        // pages are not drawn, and Agents & you's and Connection's rows
        // are. A window that is not the operator's is offered neither, so
        // it lists the same: Agents & you says where its settings are
        // changed.
        assert_eq!(listed(facts(true, false, false)), [AgentsYou, Connection]);
        // A hosted yard serves the telemetry calls to no request down the
        // link, and Providers all the same.
        assert_eq!(
            listed(facts(true, true, false)),
            [Providers, Groups, Routing, AgentsYou, Connection]
        );
        // A yard from before Providers that serves Telemetry.
        assert_eq!(
            listed(facts(true, false, true)),
            [AgentsYou, Connection, Telemetry]
        );
        // The yard away: only what needs no answer from it. Agents & you
        // is read through yardr on the yard's home, or is its sentence.
        assert_eq!(listed(facts(false, true, true)), [AgentsYou, Connection]);
        assert_eq!(listed(facts(false, false, false)), [AgentsYou, Connection]);
        // A yard of this machine whose system has a service manager: all
        // seven, Start at login last, and it stays while the yard is away.
        assert_eq!(
            listed(near(true, true, true)),
            [
                Providers,
                Groups,
                Routing,
                AgentsYou,
                Connection,
                Telemetry,
                StartAtLogin
            ]
        );
        assert_eq!(
            listed(near(false, true, true)),
            [AgentsYou, Connection, StartAtLogin]
        );
    }

    /// The entry shown is the one chosen while it is listed, and else the
    /// first listed; the chosen one stays the window's, so it is back when
    /// it is listed again.
    #[test]
    fn the_entry_shown_falls_to_the_first_listed_where_its_own_went() {
        use YardEntry::{AgentsYou, Connection, Groups, Providers, Routing};
        let all = [Providers, Groups, Routing, AgentsYou, Connection];
        let away = [AgentsYou, Connection];
        assert_eq!(shown(Groups, &all), Groups);
        assert_eq!(shown(Groups, &away), AgentsYou);
        assert_eq!(shown(Connection, &away), Connection);
        assert_eq!(shown(Routing, &all), Routing);
    }

    /// The Yard entries' count lines say what their rows show, once the
    /// yard has said, and nothing where no row has a count.
    #[test]
    fn entry_count_lines_say_what_their_rows_show() {
        assert_eq!(
            agents_you_count(Some(1), Some(false)).as_deref(),
            Some("Show me \u{b7} shell cards off")
        );
        assert_eq!(
            agents_you_count(Some(3), Some(true)).as_deref(),
            Some("Just report \u{b7} shell cards on")
        );
        assert_eq!(agents_you_count(Some(0), None).as_deref(), Some("Guide me"));
        assert_eq!(
            agents_you_count(None, Some(false)).as_deref(),
            Some("shell cards off")
        );
        assert_eq!(agents_you_count(None, None), None);
        assert_eq!(telemetry_count(Some("on")).as_deref(), Some("on"));
        assert_eq!(telemetry_count(Some("off")).as_deref(), Some("off"));
        assert_eq!(telemetry_count(None), None);
        assert_eq!(start_at_login_count(Some(true)).as_deref(), Some("on"));
        assert_eq!(start_at_login_count(Some(false)).as_deref(), Some("off"));
        assert_eq!(start_at_login_count(None), None);
    }

    /// The view's head names the open yard as the switcher lists it, says
    /// under it how the yard is reached, and tells a window that is not its
    /// operator so: a yard of this machine, one paired at an address, and a
    /// hosted yard of another account, which the person reaches as a member.
    #[test]
    fn the_head_names_the_yard_how_it_is_reached_and_a_window_that_is_not_its_operator() {
        let head = |yard: &settings::Yard, operator: bool| {
            yard_head(yard.title(), Some(Footplate::yard_reach(yard)), operator)
        };
        let near = settings::Yard {
            name: "this machine".into(),
            ..Default::default()
        };
        assert_eq!(head(&near, true), ["this machine", "by this run's socket"]);
        let paired = settings::Yard {
            name: "airy".into(),
            address: "airy.local:8789".into(),
            token_file: "airy.token".into(),
            ..Default::default()
        };
        assert_eq!(head(&paired, true), ["airy", "airy.local:8789"]);
        let member = settings::Yard {
            name: "plantime".into(),
            address: "my.yardr.dev".into(),
            token_file: "plantime.token".into(),
            session_file: "plantime.session".into(),
            account: "chris@example.com".into(),
            edge_yard: "ana/plantime".into(),
            ..Default::default()
        };
        assert_eq!(
            head(&member, false),
            [
                "plantime — member of ana's yard",
                "my.yardr.dev · signed in as chris@example.com",
                "you are not its operator",
            ]
        );
        // A yard the environment names is told whole in its name, with no
        // reach of its own.
        assert_eq!(
            yard_head("the yard at airy.local:8789".into(), None, false),
            ["the yard at airy.local:8789", "you are not its operator"]
        );
    }
}
