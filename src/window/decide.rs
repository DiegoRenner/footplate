//! Decide's pane and column (yardr-design-585f's held frame, the space as
//! yardr-design-b95y's pick B): every card that waits on the person is a
//! band, the asks first, oldest first, then the parked beads under a quiet
//! head of their own, oldest first, folded past five behind a "▸ N more" row,
//! and the one the person is on opens in place to its
//! whole card with its answer row at its foot. The pane is the one scroller
//! (`Footplate::decision`); while the open band's foot is below the fold its
//! answer row is drawn again, pinned to the pane's foot, with the next card's
//! line over it. The column has the three sections: Waiting for you with a
//! row per depot (which filters the pane), Put aside and Answered.

use gpui::{
    Anchor, AnyElement, ClipboardItem, Context, Div, Focusable, FontWeight, SharedString, Window,
    anchored, deferred, div, prelude::*, px, rems,
};

use super::Footplate;
use super::agents::{MenuItem, Tone, band_shell, key_bar_fitted, menu_list};
use super::ask::answer_move_button;
use super::chrome::row_shell;
use super::providers::{PANE_HEAD, pill};
use super::ui::{field, keys_hint, shorten};
use super::waiting::{MOVE_HELD, MOVE_UNDERWAY, NEEDS_NOTE};
use crate::api::DecidedAsk;
use crate::model::{
    self, CardKind, DecideCard, DecisionDetail, Model, Selected, WaitingDetail, decide_kinds,
    decide_line,
};
use crate::select;
use crate::theme::{Palette, TYPE_BODY, TYPE_CODE, TYPE_LABEL, TYPE_META, TYPE_QUESTION};

/// A closed band's height, as the drawing has it.
const BAND_CLOSED: f32 = 44.;
/// The gap between two bands.
const BAND_GAP: f32 = 6.;
/// The pane's sides, the bands' inset from its edges.
const PANE_SIDE: f32 = 24.;
/// The ⋯ control's square.
const DOTS: f32 = 28.;
/// The pane's scroll thumb's width.
const THUMB: f32 = 4.;
/// The chars a closed band's question shows before an ellipsis, and the
/// next card's line's.
const HEAD_CHARS: usize = 120;
/// The parked beads the pane draws before their "N more" row, while the
/// open card is not one past them: a long triage queue folds, so that the
/// asks above it are not lost in it.
pub(crate) const PARKED_FOLD: usize = 5;

/// Which of the column's sections the pane shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum DecideSection {
    /// Every card that waits on the person, or a depot's.
    #[default]
    Waiting,
    /// The asks put aside, until they come back.
    Aside,
    /// Today's answers.
    Answered,
}

/// A card's name among the bands: its bead, and its ask where it is one.
pub(crate) fn card_key(card: &DecideCard) -> String {
    match card.ask {
        Some(ask) => format!("{} {ask}", card.bead),
        None => card.bead.clone(),
    }
}

/// The key a card's ⋯ menu is kept open by in `providers_menu`.
pub(crate) fn menu_key(card: &DecideCard) -> String {
    format!("decide {}", card_key(card))
}

/// The key that is ⌘ on macOS and Ctrl elsewhere, as a chip spells it.
fn secondary() -> &'static str {
    match cfg!(target_os = "macos") {
        true => "\u{2318}",
        false => "Ctrl+",
    }
}

/// The open band's head line, left: the bead, what the card asks, its
/// depot (`yd-p1js · question · the yard`).
pub(crate) fn head_left(card: &DecideCard) -> String {
    format!("{} · {} · {}", card.bead, card.kind.word(), card.depot)
}

/// The open band's head line, right: where the card stands among those
/// shown and how long it waits (`18 of 36 · waiting 14d`).
pub(crate) fn head_right(at: usize, of: usize, waits: &str) -> String {
    match waits.is_empty() {
        true => format!("{} of {of}", at + 1),
        false => format!("{} of {of} · waiting {waits}", at + 1),
    }
}

/// The key hint bar's keys for the open card (b95y's S3): the picks, as
/// many as the card has options (up to nine) in one cap, and what Enter or ⌘Enter
/// sends, then put aside and decline on an ask, then the keys of the pane.
pub(crate) fn bar_keys(kind: CardKind, options: usize, ask: bool) -> Vec<(String, String)> {
    let mut keys: Vec<(String, String)> = Vec::new();
    // One cap for the picks, as the frames write them: `1`, `1 2`, `1–4`.
    let picks = match options.min(9) {
        0 => String::new(),
        1 => "1".to_string(),
        2 => "1 2".to_string(),
        n => format!("1\u{2013}{n}"),
    };
    match kind {
        CardKind::Run | CardKind::Setup => {
            keys.push((format!("{}\u{23ce}", secondary()), "approve".into()))
        }
        CardKind::Triage | CardKind::Move => {
            if !picks.is_empty() {
                keys.push((picks, "answer".into()));
            }
        }
        CardKind::Question => {
            if !picks.is_empty() {
                keys.push((picks, "pick".into()));
            }
            keys.push(("\u{23ce}".into(), "answer".into()));
        }
    }
    if ask {
        keys.push(("x".into(), "put aside".into()));
        keys.push(("d".into(), "decline".into()));
    }
    keys.push(("\u{2191}\u{2193}".into(), "card".into()));
    keys.push(("pgup pgdn".into(), "scroll".into()));
    keys.push((".".into(), "menu".into()));
    keys.push(("e".into(), "whole bead".into()));
    keys.push((format!("{}Z", secondary()), "take the answer back".into()));
    keys
}

/// Whether the open band's foot is below the pane's (b95y's B2): from the
/// band's layout bounds, which the scroll handle keeps free of the offset,
/// the offset now, and the pane's bounds. A band wholly below the pane is
/// not pinned: none of it shows.
pub(crate) fn foot_below(top: f32, bottom: f32, offset: f32, pane_bottom: f32) -> bool {
    top + offset < pane_bottom && bottom + offset > pane_bottom + 1.
}

impl Footplate {
    /// The column's rows in Decide: Waiting for you with what waits and a
    /// row per depot, Put aside and Answered, each with its count line.
    pub(crate) fn decide_column(
        &self,
        model: &Model,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let all = model.decide_all();
        let filter = model.decide_depot().map(str::to_string);
        let now = chrono::Local::now();
        let aside = model.put_aside().len();
        let answered = model.answered_today(&now).len();
        let mono = select::mono(cx);
        let section = self.decide_section;
        let entry = |id: &'static str, name: &'static str, line: String, chosen: bool| {
            row_shell(id.to_string(), chosen, palette).child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(rems(TYPE_LABEL))
                            .font_weight(FontWeight::MEDIUM)
                            .child(name),
                    )
                    .child(
                        div()
                            .debug_selector(move || format!("{id} count"))
                            .truncate()
                            .text_size(rems(TYPE_META))
                            .text_color(palette.faint)
                            .child(line),
                    ),
            )
        };
        let mut rows: Vec<AnyElement> = Vec::new();
        rows.push(
            entry(
                "decide waiting",
                "Waiting for you",
                decide_line(&all),
                section == DecideSection::Waiting && filter.is_none(),
            )
            .on_click(cx.listener(|this, _, _, cx| this.show_decide(DecideSection::Waiting, cx)))
            .into_any_element(),
        );
        for (depot, count) in model.decide_depots() {
            let chosen = section == DecideSection::Waiting && filter.as_deref() == Some(&depot);
            let id = format!("decide depot {depot}");
            let count_id = format!("{id} count");
            let pick = depot.clone();
            rows.push(
                div()
                    .id(SharedString::from(id.clone()))
                    .debug_selector(move || id.clone())
                    .mx_1()
                    .pl(px(22.))
                    .pr(px(10.))
                    .py(px(4.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .text_size(rems(TYPE_META))
                    .map(|el| match chosen {
                        true => el.bg(palette.hover).text_color(palette.text),
                        false => el
                            .text_color(palette.faint)
                            .hover(|style| style.bg(palette.hover)),
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.decide_section = DecideSection::Waiting;
                        this.providers_menu = None;
                        let depot = pick.clone();
                        this.change(cx, |m| m.set_decide_depot(Some(depot)));
                    }))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .when_some(mono.clone(), |el, mono| el.font_family(mono))
                            .child(depot),
                    )
                    .child(
                        div()
                            .debug_selector(move || count_id.clone())
                            .flex_none()
                            .child(count.to_string()),
                    )
                    .into_any_element(),
            );
        }
        rows.push(
            entry(
                "decide aside",
                "Put aside",
                match aside {
                    0 => "none".to_string(),
                    n => format!("{n} put aside"),
                },
                section == DecideSection::Aside,
            )
            .mt_2()
            .on_click(cx.listener(|this, _, _, cx| this.show_decide(DecideSection::Aside, cx)))
            .into_any_element(),
        );
        rows.push(
            entry(
                "decide answered",
                "Answered",
                match answered {
                    0 => "none today".to_string(),
                    n => format!("{n} today"),
                },
                section == DecideSection::Answered,
            )
            .on_click(cx.listener(|this, _, _, cx| this.show_decide(DecideSection::Answered, cx)))
            .into_any_element(),
        );
        rows
    }

    /// Shows a section of the column in the pane: the waiting cards with
    /// every depot (the first card opens where none is), or the asks put
    /// aside, or today's answers.
    pub(crate) fn show_decide(&mut self, section: DecideSection, cx: &mut Context<Self>) {
        self.decide_section = section;
        self.providers_menu = None;
        self.decide_parked_all = false;
        self.decide_opened.set(None);
        if section == DecideSection::Waiting {
            self.change(cx, |m| {
                let mut effects = m.set_decide_depot(None);
                if m.open_card(&m.decide_cards()).is_none() {
                    effects.extend(m.step_card(0));
                }
                effects
            });
            return;
        }
        cx.notify();
    }

    /// Decide's pane: the head with its count pills, the bands in the one
    /// scroller, the pinned answer row and the next card's line while the
    /// open band's foot is below the fold, the scroll thumb where the bands
    /// overrun the pane, and the key hint bar.
    pub(crate) fn talk_decide(
        &self,
        model: &Model,
        window: &Window,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        if self.decide_section != DecideSection::Waiting {
            return self.talk_decided_bands(model, palette, cx);
        }
        let cards = model.decide_cards();
        let open = model.open_card(&cards);
        let asks = asks_in(&cards);
        // Opening a card stands its band's top at the pane's top. Until the card's bead is read
        // the band is short and the pane may have nothing to scroll, so the
        // band is stood there again once it is read.
        let opened = open.map(|at| card_key(&cards[at]));
        let was = self.decide_opened.take();
        if opened != was {
            self.decide_aligned.set(false);
        }
        if let Some(at) = open
            && !self.decide_aligned.get()
        {
            // In place of the window's own scroll to the row's first item,
            // which would stand a long first band at its foot.
            self.decision
                .scroll_to_top_of_item(band_item(shot_lead(at), asks));
            self.decide_aligned.set(model.has_bead(&cards[at].bead));
        }
        self.decide_opened.set(opened);
        let pills: Vec<Div> = decide_kinds(&cards)
            .into_iter()
            .map(|(kind, n)| {
                let selector: &'static str = match kind {
                    CardKind::Triage => "decide pill triage",
                    CardKind::Question => "decide pill question",
                    CardKind::Run => "decide pill run",
                    CardKind::Setup => "decide pill setup",
                    CardKind::Move => "decide pill move",
                };
                pill(selector, kind.pill(n), false, false, palette)
            })
            .collect();
        let head = div()
            .h(px(PANE_HEAD))
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .px_6()
            .border_b_1()
            .border_color(palette.line)
            .child(
                div()
                    .debug_selector(|| "decide head".to_string())
                    .flex_none()
                    .text_size(rems(TYPE_LABEL + 0.0625))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Decide"),
            )
            .child(div().flex_1())
            .children(pills);
        let mut bands = div()
            .id("decision")
            .debug_selector(|| "decide bands".to_string())
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.decision)
            .px(px(PANE_SIDE))
            .py_4()
            .flex()
            .flex_col()
            .gap(px(BAND_GAP));
        let now = chrono::Utc::now();
        // A parked bead's note line is drawn once `i` has asked for it, or
        // while it holds words. Where it is not drawn the line keeps no keys
        // (the window gives it them as it starts), so that what is typed
        // never goes into a line no one sees: a number picks a move.
        let parked = open
            .map(|at| &cards[at])
            .filter(|card| card.ask.is_none())
            .map(|card| card.bead.clone());
        let noting =
            parked.is_none() || self.decide_note == parked || !self.line.read(cx).text().is_empty();
        if !noting && self.line.focus_handle(cx).is_focused(window) {
            let view = cx.entity().downgrade();
            window.on_next_frame(move |window, cx| {
                if let Some(view) = view.upgrade() {
                    let focus = view.read(cx).focus.clone();
                    window.focus(&focus, cx);
                }
            });
        }
        // The parked beads stand after the asks, under their head, and fold
        // past `PARKED_FOLD` unless the person unfolded them or the open card
        // is one past the fold (↓ walks into it).
        let parked_n = cards.len() - asks;
        let unfolded = self.decide_parked_all || open.is_some_and(|at| at >= asks + PARKED_FOLD);
        let drawn = match unfolded {
            true => cards.len(),
            false => cards.len().min(asks + PARKED_FOLD),
        };
        for (at, card) in cards.iter().enumerate().take(drawn) {
            if at == asks {
                bands = bands.child(parked_head(parked_n, palette));
            }
            bands = bands.child(match Some(at) == open {
                true => self.open_band(model, card, (at, cards.len()), noting, palette, cx),
                false => self.closed_band(card, &now, palette, cx),
            });
        }
        if drawn < cards.len() {
            bands = bands.child(
                div()
                    .id("decide parked more")
                    .debug_selector(|| "decide parked more".to_string())
                    .flex_none()
                    .px_3()
                    .py_1()
                    .cursor_pointer()
                    .text_size(rems(TYPE_META))
                    .text_color(palette.faint)
                    .hover(|style| style.text_color(palette.text))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.decide_parked_all = true;
                        cx.notify();
                    }))
                    .child(format!("▸ {} more", cards.len() - drawn)),
            );
        }
        if cards.is_empty() {
            bands = bands.child(
                div()
                    .pt_8()
                    .flex()
                    .justify_center()
                    .text_color(palette.faint)
                    .child("Nothing to decide."),
            );
        }
        // The pinned foot, while the open band's foot is below the fold: the
        // next card's line over the answer row, at the band's width.
        let pinned = self.decide_pinned(model);
        self.recheck_pinned(pinned, window, cx);
        let foot = match (pinned, open) {
            (true, Some(at)) => self.pinned_foot(model, &cards, at, palette, cx),
            _ => None,
        };
        // The thumb, only where the bands overrun the pane.
        let max = f32::from(self.decision.max_offset().y);
        let pane = self.decision.bounds();
        let thumb = (max > 0.5).then(|| {
            let view = f32::from(pane.size.height);
            let total = view + max;
            let length = (view * view / total).max(24.);
            let at = -f32::from(self.decision.offset().y) / max * (view - length);
            div()
                .debug_selector(|| "decide thumb".to_string())
                .absolute()
                .right(px(3.))
                .top(px(at.clamp(0., view - length)))
                .w(px(THUMB))
                .h(px(length))
                .rounded(px(THUMB / 2.))
                .bg(palette.strong)
        });
        let keys = match open.map(|at| &cards[at]) {
            Some(card) => {
                let options = match card.ask {
                    Some(ask) => model
                        .decision_detail(&card.bead, &now)
                        .and_then(|d| d.asks.into_iter().find(|a| a.ask == ask))
                        .map_or(0, |a| a.options.len()),
                    None => model
                        .waiting_detail(&card.bead, &now)
                        .map_or(0, |d| d.moves.len()),
                };
                bar_keys(card.kind, options, card.ask.is_some())
            }
            None => vec![("\u{2191}\u{2193}".into(), "card".into())],
        };
        let keys: Vec<(&str, &str)> = keys.iter().map(|(k, w)| (k.as_str(), w.as_str())).collect();
        div()
            .debug_selector(|| "decide pane".to_string())
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .children(self.reconnect_strip(palette))
            .child(head)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(bands)
                    .children(foot)
                    .children(thumb),
            )
            .when(!model.notice.is_empty(), |el| {
                el.child(
                    div()
                        .px_6()
                        .py_1()
                        .text_sm()
                        .text_color(palette.warn)
                        .child(format!("! {}", model.notice)),
                )
            })
            .child(
                key_bar_fitted("decide", &keys, palette, cx)
                    .child(keys_hint("keys hint card", palette, cx).flex_none()),
            )
    }

    /// Whether the open band's answer row stands pinned at the pane's foot:
    /// from the bounds the last frame laid out (one frame late is fine).
    pub(crate) fn decide_pinned(&self, model: &Model) -> bool {
        let cards = model.decide_cards();
        let Some(at) = model.open_card(&cards) else {
            return false;
        };
        let Some(band) = self
            .decision
            .bounds_for_item(band_item(at, asks_in(&cards)))
        else {
            return false;
        };
        foot_below(
            f32::from(band.top()),
            f32::from(band.bottom()),
            f32::from(self.decision.offset().y),
            f32::from(self.decision.bounds().bottom()),
        )
    }

    /// After the frame, asks again whether the answer row is pinned, with the
    /// bounds that frame laid out, and draws again where it changed: a band
    /// just opened or grown is measured only once it is drawn.
    fn recheck_pinned(&self, drawn: bool, window: &Window, cx: &mut Context<Self>) {
        let view = cx.entity().downgrade();
        window.on_next_frame(move |_, cx| {
            if let Some(view) = view.upgrade() {
                view.update(cx, |this, cx| {
                    let now = this.model.as_ref().is_some_and(|m| this.decide_pinned(m));
                    if now != drawn {
                        cx.notify();
                    }
                });
            }
        });
    }

    /// The pinned foot: the next card's line (none on the last card), then
    /// the open card's answer row, in the band's fill between its side
    /// edges, with a shadow over it.
    fn pinned_foot(
        &self,
        model: &Model,
        cards: &[DecideCard],
        at: usize,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let answers = self.band_answers(model, &cards[at], "pinned ", palette, cx)?;
        let mono = select::mono(cx);
        let next = cards.get(at + 1).map(|next| {
            let id = next.bead.clone();
            div()
                .id("decide next")
                .debug_selector(|| "decide next".to_string())
                .flex()
                .items_center()
                .gap_3()
                .pb(px(10.))
                .mb(px(10.))
                .border_b_1()
                .border_color(palette.line)
                .cursor_pointer()
                .text_size(rems(TYPE_META))
                .text_color(palette.faint)
                .hover(|style| style.text_color(palette.text))
                .on_click(cx.listener(|this, _, _, cx| this.step_decide(1, cx)))
                .child(
                    div()
                        .flex_none()
                        .text_size(rems(TYPE_CODE))
                        .when_some(mono, |el, mono| el.font_family(mono))
                        .child(id),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(shorten(&next.head, HEAD_CHARS)),
                )
        });
        Some(
            div()
                .debug_selector(|| "decide pinned".to_string())
                .occlude()
                .absolute()
                .bottom_0()
                .left(px(PANE_SIDE))
                .right(px(PANE_SIDE))
                .bg(palette.hover)
                .border_1()
                .border_b_0()
                .border_color(palette.strong)
                .px(px(16.))
                .pt(px(12.))
                .pb(px(14.))
                .shadow(vec![gpui::BoxShadow {
                    color: palette.shadow.into(),
                    offset: gpui::point(px(0.), px(-10.)),
                    blur_radius: px(18.),
                    spread_radius: px(0.),
                    inset: false,
                }])
                .children(next)
                .child(answers),
        )
    }

    /// Opens the card `by` after the open one, as ↑↓ and the next card's
    /// line do: its band's top meets the pane's top.
    pub(crate) fn step_decide(&mut self, by: isize, cx: &mut Context<Self>) {
        let Some(model) = self.model.as_ref() else {
            return;
        };
        let cards = model.decide_cards();
        if cards.is_empty() {
            return;
        }
        let at = match model.open_card(&cards) {
            Some(at) => at.saturating_add_signed(by).min(cards.len() - 1),
            None => 0,
        };
        let card = cards[at].clone();
        self.open_decide(card, cx);
    }

    /// Opens a card's band: its bead's row, then its ask, each through the
    /// window's own switch, so that what is typed stays with the row or the
    /// ask it was typed for.
    pub(crate) fn open_decide(&mut self, card: DecideCard, cx: &mut Context<Self>) {
        self.providers_menu = None;
        self.declining = None;
        self.decide_note = None;
        let row = card.selected();
        if self.model.as_ref().and_then(|m| m.selected()) != Some(&row) {
            self.change(cx, |m| m.select(row));
        }
        if let Some(ask) = card.ask {
            self.select_ask(card.bead.clone(), ask, cx);
        }
    }

    /// Whether ↑↓ step Decide's cards: its pane shows the waiting cards.
    pub(crate) fn decide_steps(&self) -> bool {
        !self.sheet_open()
            && self.decide_section == DecideSection::Waiting
            && matches!(
                self.model.as_ref().and_then(|m| m.selected()),
                Some(Selected::Decision(_) | Selected::Waiting(_))
            )
            && self.mode() == model::Mode::Decisions
    }

    /// A closed band: the bead in mono, the question or title, how long it
    /// waits, and its ⋯. A press opens it.
    fn closed_band<Tz: chrono::TimeZone>(
        &self,
        card: &DecideCard,
        now: &chrono::DateTime<Tz>,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement
    where
        Tz::Offset: std::fmt::Display,
    {
        let key = card_key(card);
        let mono = select::mono(cx);
        let open = card.clone();
        band_shell(format!("decide band {key}"), Tone::Plain, palette)
            .id(SharedString::from(format!("decide band {key}")))
            .overflow_hidden()
            .h(px(BAND_CLOSED))
            .flex_row()
            .items_center()
            .px_3()
            .cursor_pointer()
            .hover(|style| style.bg(palette.hover))
            .on_click(cx.listener(move |this, _, _, cx| this.open_decide(open.clone(), cx)))
            .child(
                div()
                    .flex_none()
                    .w(px(118.))
                    .truncate()
                    .text_size(rems(TYPE_CODE))
                    .text_color(palette.faint)
                    .when_some(mono, |el, mono| el.font_family(mono))
                    .child(card.bead.clone()),
            )
            .child(
                div()
                    .debug_selector({
                        let key = key.clone();
                        move || format!("decide band head {key}")
                    })
                    .flex_1()
                    .min_w_0()
                    .pr_4()
                    .truncate()
                    .text_size(rems(TYPE_LABEL))
                    .child(shorten(&card.head, HEAD_CHARS)),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(92.))
                    .pr(px(10.))
                    .flex()
                    .justify_end()
                    .text_size(rems(TYPE_META))
                    .text_color(palette.faint)
                    .child(model::waits(&card.since, now)),
            )
            .child(self.band_dots(card, palette, cx))
            .into_any_element()
    }

    /// A band's ⋯ with its menu floating under it while it stands open.
    fn band_dots(&self, card: &DecideCard, palette: Palette, cx: &mut Context<Self>) -> Div {
        let key = menu_key(card);
        let open = self.providers_menu.as_deref() == Some(key.as_str());
        let selector = format!("decide band {} menu", card_key(card));
        let toggle = key.clone();
        let dots = div()
            .id(SharedString::from(selector.clone()))
            .debug_selector(move || selector.clone())
            .flex_none()
            .size(px(DOTS))
            .rounded(px(6.))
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
                    .hover(|style| style.bg(palette.open).text_color(palette.text)),
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.providers_menu = match this.providers_menu.as_deref() == Some(&toggle) {
                    true => None,
                    false => Some(toggle.clone()),
                };
                cx.notify();
            }))
            .child("\u{22ef}");
        div().relative().flex_none().child(dots).when(open, |el| {
            el.child(
                div()
                    .absolute()
                    .top(px(DOTS))
                    .right_0()
                    .size_0()
                    .child(deferred(
                        anchored()
                            .anchor(Anchor::TopRight)
                            .child(self.decide_menu(card, palette, cx)),
                    )),
            )
        })
    }

    /// A card's ⋯ menu: Show the bead (⏎), Copy its id (⌘C), and Put aside
    /// (x) on an ask. The drawing's Open the issue on GitHub is not offered:
    /// the window reads no issue's address from the yard.
    fn decide_menu(&self, card: &DecideCard, palette: Palette, cx: &mut Context<Self>) -> Div {
        let mut items = vec![
            MenuItem {
                word: "show",
                label: "Show the bead".into(),
                key: "\u{23ce}".into(),
                separated: false,
                red: false,
            },
            MenuItem {
                word: "copy",
                label: "Copy its id".into(),
                key: format!("{}C", secondary()),
                separated: false,
                red: false,
            },
        ];
        if card.ask.is_some() {
            items.push(MenuItem {
                word: "aside",
                label: "Put aside".into(),
                key: "X".into(),
                separated: true,
                red: false,
            });
        }
        let card = card.clone();
        menu_list(
            format!("decide band {} menu", card_key(&card)),
            items,
            DOTS / 2.,
            palette,
            cx,
            move |this, word, cx| this.decide_menu_act(&card, word, cx),
        )
    }

    /// Does what a card's menu item says, and shuts the menu.
    pub(crate) fn decide_menu_act(
        &mut self,
        card: &DecideCard,
        word: &str,
        cx: &mut Context<Self>,
    ) {
        self.providers_menu = None;
        match word {
            "copy" => {
                cx.write_to_clipboard(ClipboardItem::new_string(card.bead.clone()));
                cx.notify();
            }
            "aside" => {
                if let Some(ask) = card.ask
                    && self.write_sending(&card.bead, ask).is_none()
                {
                    self.send_later(card.bead.clone(), ask, cx);
                }
            }
            _ => {
                self.open_decide(card.clone(), cx);
                if let Some(ask) = card.ask {
                    let expanded = self.model.as_ref().is_some_and(|m| {
                        m.decision_detail(&card.bead, &chrono::Utc::now())
                            .is_some_and(|d| d.asks.iter().any(|a| a.ask == ask && a.expanded))
                    });
                    if !expanded {
                        self.expand_for(card.bead.clone(), ask, cx);
                    }
                }
            }
        }
    }

    /// The open card's menu, by `.`, where Decide shows the waiting cards.
    pub(crate) fn open_decide_menu(&mut self, cx: &mut Context<Self>) {
        if !self.decide_steps() {
            return;
        }
        let Some(model) = self.model.as_ref() else {
            return;
        };
        let cards = model.decide_cards();
        if let Some(at) = model.open_card(&cards) {
            self.providers_menu = Some(menu_key(&cards[at]));
            cx.notify();
        }
    }

    /// The card whose menu stands open in Decide, if one does: the keys
    /// its items name act on it.
    pub(crate) fn decide_menu_card(&self) -> Option<DecideCard> {
        let open = self.providers_menu.as_deref()?;
        if !self.decide_steps() {
            return None;
        }
        self.model
            .as_ref()?
            .decide_cards()
            .into_iter()
            .find(|card| menu_key(card) == open)
    }

    /// The open band: its head line, then the card whole as Decide draws
    /// it, its answer row at its foot. `(at, of)` is where it stands among
    /// the cards; `noting` draws a parked bead's note line.
    fn open_band(
        &self,
        model: &Model,
        card: &DecideCard,
        (at, of): (usize, usize),
        noting: bool,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = card_key(card);
        let now = chrono::Utc::now();
        let mono = select::mono(cx);
        let waits = model::waits(&card.since, &now);
        let head = div()
            .debug_selector({
                let key = key.clone();
                move || format!("decide open head {key}")
            })
            .flex()
            .justify_between()
            .gap_4()
            .text_size(rems(TYPE_META))
            .text_color(palette.faint)
            .when_some(mono, |el, mono| el.font_family(mono))
            .child(div().min_w_0().truncate().child(head_left(card)))
            .child(div().flex_none().child(head_right(at, of, &waits)));
        let mut band = band_shell(format!("decide band {key}"), Tone::Plain, palette)
            .debug_selector({
                let key = key.clone();
                move || format!("decide open {key}")
            })
            .bg(palette.hover)
            .border_color(palette.strong)
            .px(px(16.))
            .pt(px(14.))
            .pb(px(16.))
            .gap(px(8.))
            .child(head);
        match card.ask {
            Some(ask) => match model.decision_detail(&card.bead, &now) {
                Some(detail) if model.has_bead(&card.bead) => {
                    match detail.asks.iter().find(|a| a.ask == ask) {
                        Some(found) => {
                            band = band.child(self.decision_card(&detail, found, palette, cx));
                            // The bead's thread under the card, newest first,
                            // as the pane drew it under the asks.
                            if !detail.notes.is_empty() {
                                band = band.child(self.decision_thread(&detail, palette, cx));
                            }
                        }
                        None => band = band.child(reading(palette)),
                    }
                }
                _ => {
                    band = band
                        .child(
                            div()
                                .text_size(rems(TYPE_QUESTION))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(card.head.clone()),
                        )
                        .child(reading(palette))
                }
            },
            None => match model.waiting_detail(&card.bead, &now) {
                Some(detail) => {
                    band = band.child(self.parked_body(model, &detail, noting, palette, cx))
                }
                None => band = band.child(reading(palette)),
            },
        }
        band.into_any_element()
    }

    /// A parked bead's body in its band: its title, the first paragraph of
    /// the bead's body once it is read, and its moves as the answer row at
    /// the band's foot. The line for a move's note stands under the row only
    /// once `i` has focused it, or while it holds words; why the last move
    /// was refused, or that it waits, under that. A flow that does not
    /// resolve, or moves that stand folded, keep the moves block the Lines
    /// details draw, which says so.
    fn parked_body(
        &self,
        model: &Model,
        detail: &WaitingDetail,
        noting: bool,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let bead = detail.bead.clone();
        let about = model
            .arrival_detail(&bead)
            .map(|whole| first_paragraph(&whole.body))
            .filter(|text| !text.is_empty());
        let body = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .debug_selector({
                        let bead = bead.clone();
                        move || format!("waiting title {bead}")
                    })
                    .text_size(rems(TYPE_QUESTION))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(detail.title.clone()),
            )
            .children(
                about.map(|text| div().text_size(rems(TYPE_BODY)).max_w(px(720.)).child(text)),
            );
        if detail.folded || !detail.flow_error.is_empty() || detail.moves.is_empty() {
            return body.child(self.moves_block(detail, palette, cx));
        }
        let quiet = |selector: String, words: &str| {
            div()
                .debug_selector(move || selector.clone())
                .text_xs()
                .text_color(palette.faint)
                .child(words.to_string())
        };
        body.when(!detail.template_error.is_empty(), |el| {
            el.child(
                div()
                    .debug_selector({
                        let bead = bead.clone();
                        move || format!("waiting template error {bead}")
                    })
                    .text_sm()
                    .text_color(palette.warn)
                    .child(format!("! {}", detail.template_error)),
            )
        })
        .child(
            div()
                .pt(px(4.))
                .child(self.moves_row(detail, "", palette, cx)),
        )
        .when(noting, |el| {
            let focus = self.line.focus_handle(cx);
            el.child(field(focus, self.line.clone(), palette).debug_selector({
                let bead = bead.clone();
                move || format!("waiting note {bead}")
            }))
        })
        .children(self.refused.get(&(bead.clone(), 0)).map(|why| {
            div()
                .debug_selector({
                    let bead = bead.clone();
                    move || format!("waiting refused {bead}")
                })
                .text_sm()
                .text_color(palette.warn)
                .child(format!("! {why}"))
        }))
        .when(self.reconnecting(), |el| {
            el.child(quiet(format!("waiting held {bead}"), MOVE_HELD))
        })
        .when(
            !self.reconnecting() && self.moving.contains(&(self.session, bead.clone())),
            |el| el.child(quiet(format!("waiting underway {bead}"), MOVE_UNDERWAY)),
        )
    }

    /// A parked bead's moves as one answer row, at the band's foot and in
    /// the pinned copy, as the held frame draws a triage card's: each its
    /// number on a chip, its label and the small words of what it does
    /// (`to the backlog`, `closes it`). The pick is filled, or the first
    /// where none is picked, as the frame fills it; Enter still makes only
    /// a pick. A move that waits for a note says so in its small words and
    /// takes no press until the line holds some.
    fn moves_row(
        &self,
        detail: &WaitingDetail,
        prefix: &str,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let has_words = !self.line.read(cx).text().trim().is_empty();
        let held = self.reconnecting();
        let underway = self.moving.contains(&(self.session, detail.bead.clone()));
        let picked = detail.moves.iter().any(|how| how.chosen);
        let mut row = div().flex().flex_wrap().items_center().gap_2();
        for (at, how) in detail.moves.iter().enumerate() {
            let waits = how.note_required && !has_words;
            let click = (!waits && !held && !underway).then(|| {
                let bead = detail.bead.clone();
                let number = how.number;
                cx.listener(move |this, _: &gpui::ClickEvent, _: &mut Window, cx| {
                    this.make_move(bead.clone(), number, cx)
                })
            });
            row = row.child(answer_move_button(
                format!("{prefix}decide move {} {}", detail.bead, how.number),
                how.number.to_string(),
                how.label.clone(),
                match waits {
                    true => NEEDS_NOTE.to_string(),
                    false => how.does.clone(),
                },
                how.chosen || (!picked && at == 0),
                palette,
                cx,
                click,
            ));
        }
        row
    }

    /// The open card's answer row, for the band's foot or the pinned copy
    /// (`prefix` names its controls apart): an ask's, or a parked bead's
    /// moves. None where the card has none to draw.
    fn band_answers(
        &self,
        model: &Model,
        card: &DecideCard,
        prefix: &str,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let now = chrono::Utc::now();
        match card.ask {
            Some(ask) => {
                let detail: DecisionDetail = model.decision_detail(&card.bead, &now)?;
                let found = detail.asks.iter().find(|a| a.ask == ask)?.clone();
                Some(self.card_answers(&detail, &found, prefix, palette, cx))
            }
            None => {
                let detail = model.waiting_detail(&card.bead, &now)?;
                (!detail.moves.is_empty() && !detail.folded && detail.flow_error.is_empty())
                    .then(|| self.moves_row(&detail, prefix, palette, cx))
            }
        }
    }

    /// The pane of Put aside or Answered: a band for each, its bead, its
    /// question and what became of it; a press opens it read-only, as the
    /// history's row does.
    fn talk_decided_bands(&self, model: &Model, palette: Palette, cx: &mut Context<Self>) -> Div {
        let now = chrono::Local::now();
        let (title, asks): (&str, Vec<&DecidedAsk>) = match self.decide_section {
            DecideSection::Aside => ("Put aside", model.put_aside()),
            _ => ("Answered", model.answered_today(&now)),
        };
        let mono = select::mono(cx);
        let mut bands = div()
            .id("decided bands")
            .debug_selector(|| "decide bands".to_string())
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(PANE_SIDE))
            .py_4()
            .flex()
            .flex_col()
            .gap(px(BAND_GAP));
        if asks.is_empty() {
            bands = bands.child(
                div()
                    .pt_8()
                    .flex()
                    .justify_center()
                    .text_color(palette.faint)
                    .child(match self.decide_section {
                        DecideSection::Aside => "None put aside.",
                        _ => "None answered today.",
                    }),
            );
        }
        for ask in &asks {
            let key = format!("{} {}", ask.bead, ask.ask);
            let open = Selected::Decided(ask.bead.clone(), ask.ask);
            let outcome = model::outcome_of(ask).word().to_string();
            bands = bands.child(
                band_shell(format!("decide done {key}"), Tone::Quiet, palette)
                    .id(SharedString::from(format!("decide done {key}")))
                    .h(px(BAND_CLOSED))
                    .flex_row()
                    .items_center()
                    .px_3()
                    .cursor_pointer()
                    .hover(|style| style.bg(palette.hover))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let open = open.clone();
                        this.change(cx, |m| {
                            if !m.decided_expanded() {
                                let _ = m.toggle_decided();
                            }
                            m.select(open)
                        });
                        let _ = window;
                    }))
                    .child(
                        div()
                            .flex_none()
                            .w(px(118.))
                            .truncate()
                            .text_size(rems(TYPE_CODE))
                            .text_color(palette.faint)
                            .when_some(mono.clone(), |el, mono| el.font_family(mono))
                            .child(ask.bead.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .pr_4()
                            .truncate()
                            .text_size(rems(TYPE_LABEL))
                            .text_color(palette.faint)
                            .child(shorten(&model::row_head(&ask.question), HEAD_CHARS)),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_size(rems(TYPE_META))
                            .text_color(palette.faint)
                            .child(outcome),
                    ),
            );
        }
        div()
            .debug_selector(|| "decide pane".to_string())
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .children(self.reconnect_strip(palette))
            .child(
                div()
                    .h(px(PANE_HEAD))
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_6()
                    .border_b_1()
                    .border_color(palette.line)
                    .child(
                        div()
                            .debug_selector(|| "decide head".to_string())
                            .text_size(rems(TYPE_LABEL + 0.0625))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(div().flex_1())
                    .child(pill(
                        "decide pill done",
                        asks.len().to_string(),
                        false,
                        false,
                        palette,
                    )),
            )
            .child(bands)
    }
}

/// The band the pane is stood at for the open one at `at`: itself, or in
/// the decide-many shot (a debug build's alone) the fifth closed band above
/// it, as b95y's many frame stands the list halfway down.
fn shot_lead(at: usize) -> usize {
    #[cfg(debug_assertions)]
    if std::env::var("FOOTPLATE_SHOT").as_deref() == Ok("decide-many") {
        return at.saturating_sub(5);
    }
    at
}

/// How many of `cards` are asks: they stand first, the parked beads after.
fn asks_in(cards: &[DecideCard]) -> usize {
    cards.iter().take_while(|card| card.ask.is_some()).count()
}

/// The scroller's child that is card `at`'s band, of cards whose first
/// `asks` are asks: the parked beads' head stands before the first parked
/// band, so each of those is one child on.
fn band_item(at: usize, asks: usize) -> usize {
    match at < asks {
        true => at,
        false => at + 1,
    }
}

/// The quiet head over the parked beads, with how many the pane holds.
fn parked_head(n: usize, palette: Palette) -> Div {
    div()
        .debug_selector(|| "decide parked head".to_string())
        .flex_none()
        .flex()
        .items_baseline()
        .gap_2()
        .px_3()
        .pt_2()
        .text_size(rems(TYPE_META))
        .font_weight(FontWeight::MEDIUM)
        .text_color(palette.faint)
        .child("Parked beads")
        .child(
            div()
                .debug_selector(move || format!("decide parked count {n}"))
                .child(n.to_string()),
        )
}

/// The quiet line of a card whose bead is not read yet.
fn reading(palette: Palette) -> Div {
    div().text_color(palette.faint).child("Reading the bead.")
}

/// A bead body's first paragraph, as the triage band shows it under the
/// title: up to the first empty line, its lines joined.
pub(crate) fn first_paragraph(body: &str) -> String {
    body.trim()
        .split("\n\n")
        .next()
        .unwrap_or("")
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words of the open band and the bar are plain functions.
    #[test]
    fn the_band_and_bar_say_what_the_card_is_and_what_its_keys_do() {
        let card = DecideCard {
            bead: "yd-p1js".into(),
            ask: Some(31590),
            kind: CardKind::Question,
            depot: "the yard".into(),
            head: "Cut it?".into(),
            since: String::new(),
        };
        assert_eq!(head_left(&card), "yd-p1js · question · the yard");
        assert_eq!(head_right(17, 36, "14d"), "18 of 36 · waiting 14d");
        assert_eq!(head_right(0, 1, ""), "1 of 1");
        assert_eq!(card_key(&card), "yd-p1js 31590");
        assert_eq!(menu_key(&card), "decide yd-p1js 31590");
        let words = |keys: Vec<(String, String)>| -> Vec<String> {
            keys.into_iter().map(|(k, w)| format!("{k} {w}")).collect()
        };
        let ask = words(bar_keys(CardKind::Question, 4, true));
        assert_eq!(ask[0], "1\u{2013}4 pick");
        assert_eq!(ask[1], "\u{23ce} answer");
        assert!(ask.contains(&"pgup pgdn scroll".to_string()));
        assert!(ask.contains(&"x put aside".to_string()));
        // The answer row's button says what the bar and the column say.
        assert_eq!(super::super::asks::PUT_ASIDE, "Put aside");
        let run = words(bar_keys(CardKind::Run, 0, true));
        assert!(run[0].ends_with("\u{23ce} approve"));
        let triage = words(bar_keys(CardKind::Triage, 2, false));
        assert_eq!(triage[0], "1 2 answer");
        assert_eq!(words(bar_keys(CardKind::Move, 1, false))[0], "1 answer");
        assert!(!triage.contains(&"x put aside".to_string()));
        assert_eq!(
            words(bar_keys(CardKind::Question, 12, true))[0],
            "1\u{2013}9 pick"
        );
        // The foot is pinned while it is below the pane and some of the band
        // shows; not where the band is wholly below.
        assert!(foot_below(100., 900., 0., 700.));
        assert!(!foot_below(100., 600., 0., 700.));
        assert!(!foot_below(100., 900., -250., 700.));
        assert!(!foot_below(800., 900., 0., 700.));
        assert_eq!(
            first_paragraph("Add OpenAI GPT-Live\nto Settings.\n\nMore."),
            "Add OpenAI GPT-Live to Settings."
        );
    }
}
