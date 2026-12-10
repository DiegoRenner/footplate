//! The Shell cards switch in the Yard view's Agents & you (`yard.rs`'s
//! `agents_you_page`), as a band of that page: whether the yardmaster may
//! file a card that runs one shell command on the yard's machine. It stands as the yard tells it
//! (`Model::shell_cards`), for the operator's window alone, since the yard
//! tells it to no one else. Off goes at once; on is weighty, so the switch
//! opens the popover that asks first (`agents::confirm_popover`), floated at
//! the switch by `agents::kit_hang`, and only its Turn on sends `SetSwitch`
//! with `weighed`. A yard at an address shows where the switch stands,
//! read-only, and where it is changed.

use gpui::{Context, Div, ParentElement, Styled, div, prelude::*};

use super::Footplate;
use super::agents::{Tone, confirm_popover, failed_edge, kit_hang, switch_control};
use super::providers::Lamp;
use super::state::SwitchFor;
use super::yard::{Thing, thing_band};
use crate::model::{SHELL_CARDS, SHELL_CARDS_SENTENCE};
use crate::select;
use crate::theme::Palette;

/// The key the switch's place is kept by among the window's floated panels.
const SPOT: &str = "shell cards switch spot";

/// The band's name.
pub(crate) const NAME: &str = "Shell cards";

impl Footplate {
    /// The band under Agents & you, or none where it is not drawn
    /// ([`Footplate::shell_cards_shown`]), its name in a column `names` rems
    /// wide as the page's others. `near` is a yard of this machine, whose
    /// switch turns; one at an address shows the state alone, with where it
    /// is changed under the pointer. The sentence stays on the band, since
    /// it is what the switch is turned on under.
    pub(crate) fn shell_cards_row(
        &self,
        near: bool,
        names: f32,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let on = self.shell_cards_shown()?;
        let model = self.model.as_ref()?;
        let control = match near {
            true => {
                let switch = switch_control(
                    "shell cards switch".to_string(),
                    on,
                    match on {
                        true => "Turn off".to_string(),
                        false => "Turn on…".to_string(),
                    },
                    Some(cx.listener(move |this, _: &bool, window, cx| {
                        // The kit's Switch focuses itself on a click: the
                        // window's keys go back to the window.
                        window.focus(&this.focus, cx);
                        this.shell_cards_pull(cx);
                    })),
                );
                let popover = self.shell_cards_confirm.then(|| {
                    confirm_popover(
                        "shell cards confirm".to_string(),
                        "turn on",
                        SHELL_CARDS_SENTENCE.to_string(),
                        "Turn on",
                        palette,
                        cx,
                        Footplate::shell_cards_cancel,
                        |this, cx| this.shell_cards_turn(true, cx),
                    )
                });
                kit_hang(
                    div().flex_none().child(switch),
                    SPOT.to_string(),
                    &self.panel_spots,
                    popover,
                )
                .into_any_element()
            }
            false => div()
                .debug_selector(|| "shell cards state".to_string())
                .flex_none()
                .child(match on {
                    true => "on",
                    false => "off",
                })
                .into_any_element(),
        };
        let said = model.shell_cards_said();
        let mut thing = Thing::new("shell cards", NAME, palette);
        thing.lamp = Some(match (said.is_some(), on) {
            (true, _) => Lamp::Failed,
            (false, true) => Lamp::Ok,
            (false, false) => Lamp::Off,
        });
        thing.tone = match on {
            true => Tone::Plain,
            false => Tone::Quiet,
        };
        thing.edge = said.is_some().then(|| failed_edge(palette));
        if !near {
            thing.tip = Some(format!(
                "Changed on {}, with yardr settings set {SHELL_CARDS}.",
                self.yard
            ));
        }
        thing.under = self.shell_cards_busy.map(|turning| {
            div()
                .debug_selector(|| "shell cards busy".to_string())
                .child(match turning {
                    true => "Turning on…",
                    false => "Turning off…",
                })
                .into_any_element()
        });
        thing.right.push(control);
        thing.below.push(
            div()
                .debug_selector(|| "shell cards sentence".to_string())
                .text_sm()
                .text_color(palette.faint)
                .child(SHELL_CARDS_SENTENCE)
                .into_any_element(),
        );
        thing.below.extend(said.map(|said| {
            div()
                .debug_selector(|| "shell cards said".to_string())
                .text_color(palette.warn)
                .child(said.to_string())
                .into_any_element()
        }));
        Some(thing_band(thing, names, select::mono(cx).as_ref(), palette))
    }

    /// Where the switch stands, where its row is drawn: for the operator's
    /// window, on an entry that names a yard home, and not while the yard is
    /// away, since what the yard last told may no longer stand.
    pub(crate) fn shell_cards_shown(&self) -> Option<bool> {
        let model = self.model.as_ref()?;
        let drawn = model.shell_cards_offered()
            && self.down.is_none()
            && !matches!(self.switch_for(), SwitchFor::NoHome);
        drawn.then(|| model.shell_cards())
    }

    /// A press on the switch: on turns off at once; off asks first, and
    /// sends nothing until the popover's Turn on. Nothing while a change is
    /// underway.
    pub(crate) fn shell_cards_pull(&mut self, cx: &mut Context<Self>) {
        if self.shell_cards_busy.is_some() {
            return;
        }
        let Some(model) = self.model.as_ref() else {
            return;
        };
        if !model.shell_cards_offered() {
            return;
        }
        match model.shell_cards() {
            true => self.shell_cards_turn(false, cx),
            // A press on the switch with the popover open first shuts it
            // as a press outside it, then opens it again here: it stays.
            false => {
                self.shell_cards_confirm = true;
                cx.notify();
            }
        }
    }

    /// The popover's Cancel, esc, or a press outside it: nothing is sent.
    pub(crate) fn shell_cards_cancel(&mut self, cx: &mut Context<Self>) {
        self.shell_cards_confirm = false;
        cx.notify();
    }

    /// Sends the switch's change: on with `weighed`, which only the
    /// popover's Turn on calls for, off with none. The switch then stands
    /// as the yard answers it; a refusal, or no answer, is said under the
    /// row and the switch stays as it was told.
    pub(crate) fn shell_cards_turn(&mut self, on: bool, cx: &mut Context<Self>) {
        self.shell_cards_confirm = false;
        if self.shell_cards_busy.is_some() {
            return;
        }
        self.shell_cards_busy = Some(on);
        cx.notify();
        self.ask(
            cx,
            move |client, me| client.set_switch(SHELL_CARDS, on, me, on),
            move |this, changed, cx| {
                this.shell_cards_busy = None;
                if let Some(model) = this.model.as_mut() {
                    match changed {
                        Ok(change) => model.shell_cards_set(&change),
                        Err(err) => model.shell_cards_refused(&err),
                    }
                }
                cx.notify();
            },
        );
    }
}
