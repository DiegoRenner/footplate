//! The Yard view's own: the entries its list column holds and which of
//! them a window lists, the head of the open yard over them, and the pages
//! that came from the settings, where a row changes with the open yard.
//! The view itself, its tile and the operator's three pages (Providers,
//! Agent groups and Routing) are [`super::agents`]'s.
//!
//! An entry is listed where at least one of its rows is drawn for the
//! window, by each row's own condition ([`listed`]): Connection for every
//! window, the yard away or not, the operator's three where the yard
//! answers and serves Providers to the window. The entry shown is the one
//! picked while it is listed, else the first listed ([`shown`]).

use gpui::{AnyElement, Context, Div, FontWeight, Window, div, prelude::*, px, rems};
use gpui_kit::component::button::Button;

use super::Footplate;
use super::metrics::{AGENTS_LIST, pane_width_at};
use super::providers::meta_line;
use super::ui::{input as kit_input, kit_link};
use crate::model::Model;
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
    /// Where the yard's web view and its live pages are reached from this
    /// machine: kept in footplate's own file, but each the open yard's.
    Connection,
}

impl YardEntry {
    /// The entries in the order the list has them.
    pub const ALL: [YardEntry; 4] = [
        YardEntry::Providers,
        YardEntry::Groups,
        YardEntry::Routing,
        YardEntry::Connection,
    ];

    /// The entry's name, as its row and its pane's head say it.
    pub fn name(self) -> &'static str {
        match self {
            YardEntry::Providers => "Providers",
            YardEntry::Groups => "Agent groups",
            YardEntry::Routing => "Routing",
            YardEntry::Connection => "Connection",
        }
    }

    /// The word the debug selectors of the entry's row stand under.
    pub(crate) fn key(self) -> &'static str {
        match self {
            YardEntry::Providers => "providers",
            YardEntry::Groups => "groups",
            YardEntry::Routing => "routing",
            YardEntry::Connection => "connection",
        }
    }
}

/// What the entries' rows are drawn by: whether the yard answers now, and
/// whether it serves Providers to this window (`Model::providers_offered`:
/// the window is the operator's and the yard has the call).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Facts {
    pub live: bool,
    pub providers: bool,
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
            // The web view and the run base are drawn for every window
            // (of the one yard the environment names, each as the line that
            // says none is kept), and neither asks the yard.
            YardEntry::Connection => true,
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
        })
    }

    /// The entry the view shows ([`shown`]): the one picked, or the first
    /// listed where that is not.
    pub(crate) fn yard_entry(&self) -> YardEntry {
        shown(self.agents_entry, &self.yard_entries())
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings;

    #[test]
    fn the_view_has_four_entries_and_a_step_goes_round_the_ones_listed() {
        assert_eq!(
            YardEntry::ALL.map(YardEntry::name),
            ["Providers", "Agent groups", "Routing", "Connection"]
        );
        assert_eq!(YardEntry::default(), YardEntry::Providers);
        let all = YardEntry::ALL;
        let mut entry = YardEntry::Providers;
        let mut seen = Vec::new();
        for _ in 0..5 {
            entry = step(&all, entry, 1);
            seen.push(entry);
        }
        assert_eq!(
            seen,
            [
                YardEntry::Groups,
                YardEntry::Routing,
                YardEntry::Connection,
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
    /// it, Connection for every window, the yard away or not. Read from the
    /// rows' conditions, not from a table of windows.
    #[test]
    fn an_entry_is_listed_where_one_of_its_rows_is_drawn_for_the_window() {
        use YardEntry::{Connection, Groups, Providers, Routing};
        let facts = |live, providers| Facts { live, providers };
        // An operator on a yard that serves Providers, and answers.
        assert_eq!(
            listed(facts(true, true)),
            [Providers, Groups, Routing, Connection]
        );
        // An operator on a yard from before Providers: its pages are not
        // drawn, and Connection's rows are. A window that is not the
        // operator's is offered no Providers either, so it lists the same.
        assert_eq!(listed(facts(true, false)), [Connection]);
        // An operator on a yard of this machine on a system with no service
        // manager: nothing listed so far reads the service manager (Start
        // at login, which does, is not an entry yet), so the list is the
        // operator's whole.
        assert_eq!(
            listed(facts(true, true)),
            [Providers, Groups, Routing, Connection]
        );
        // The yard away: only what needs no answer from it.
        assert_eq!(listed(facts(false, true)), [Connection]);
        assert_eq!(listed(facts(false, false)), [Connection]);
    }

    /// The entry shown is the one chosen while it is listed, and else the
    /// first listed; the chosen one stays the window's, so it is back when
    /// it is listed again.
    #[test]
    fn the_entry_shown_falls_to_the_first_listed_where_its_own_went() {
        use YardEntry::{Connection, Groups, Providers, Routing};
        let all = [Providers, Groups, Routing, Connection];
        assert_eq!(shown(Groups, &all), Groups);
        assert_eq!(shown(Groups, &[Connection]), Connection);
        assert_eq!(shown(Connection, &[Connection]), Connection);
        assert_eq!(shown(Routing, &all), Routing);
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
