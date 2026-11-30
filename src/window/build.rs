//! Build, the third view of a flow's pane: the depot's line drawn from the
//! yard's `Line` read as one track of round stages, the way the kit draws it
//! (`Build.jsx` and `window.css` of yardr-design). Each stage is a disc with
//! its runner's glyph, its name and who works it under it; a run of stages
//! with one way in and one way out that the pane has no room for is one fold
//! stop, which a press opens in place; the outcomes that go back or past the
//! next stage are dashed curves under the track with their words, and under
//! the track stand the depot's other flows, each a route strip. A press on a
//! stage picks it. Nothing is edited here yet. The read is the drawer's and
//! the Line window's (`Model::read_build_line`), and the rules of what folds
//! and what is drawn are the model's (`build_runs`, `build_routes`).

use std::collections::HashSet;

use gpui::{
    AnyElement, Context, FontWeight, Rgba, SharedString, Window, canvas, deferred, div, prelude::*,
    px, rems,
};

use super::Footplate;
use super::metrics::{
    BUILD_DISC, BUILD_FOLD, BUILD_LEVEL, build_floor, build_levels, build_name_budget, build_room,
    build_track, build_who_budget,
};
use super::ui::{
    bot_glyph, person_glyph, select_field, select_list, select_option, shorten, small_button,
    terminal_glyph_at,
};
use crate::api::{LineFlow, LineStage};
use crate::model::{self, BuildStop, FlowView, Model, Selected};
use crate::select;
use crate::theme::{
    Palette, TYPE_BODY, TYPE_CODE, TYPE_META, TYPE_QUESTION, TYPE_SECTION, TYPE_TITLE,
};

/// The stage Build has picked: its depot, flow (name and type) and stage.
/// A press on a stage picks it, and another press on it lets it go.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BuildPick {
    pub(crate) depot: String,
    pub(crate) flow: String,
    pub(crate) flow_type: String,
    pub(crate) stage: String,
}

/// A run of the track a press opened: its depot, its flow's key and its
/// first stage.
pub(crate) type BuildOpen = (String, String, String);

/// A glyph's size in a disc, as the kit draws it.
const GLYPH: f32 = 18.;

/// How far above the track's centre the words of an exit stand, and how far
/// below the disc's foot the stage's name does, in pixels, as drawn.
const EXIT_ABOVE: f32 = 40.;
const NAME_BELOW: f32 = 10.;

/// How wide a route strip of another flow is held at least, in pixels: its
/// stops stand in a row of two or three, not one under another.
const STRIP_MIN: f32 = 240.;

/// What a char of the meta role takes across at the usual text size, in
/// pixels, as DejaVu Sans draws it: the room the words under a curve ask of
/// the levels it is stacked in.
const META_CHAR: f32 = 6.4;

/// What a curve's stubs and corner take before its run: the stub the kit
/// draws, and the corner's radius.
const CURVE_STUB: f32 = 6.;
const CURVE_CORNER: f32 = 20.;

impl Footplate {
    /// The head's segmented sets which view of the flow stands. Build reads
    /// the depot's line, and what a press opened on its track stands only
    /// while it does.
    pub(crate) fn set_flow_view(&mut self, view: FlowView, cx: &mut Context<Self>) {
        self.build_depots = false;
        if view != FlowView::Build {
            self.build_open.clear();
        }
        self.change(cx, |m| m.set_flow_view(view));
    }

    /// A press on a stage picks it, and a press on the one picked lets it
    /// go.
    fn build_pick_stage(&mut self, pick: BuildPick, cx: &mut Context<Self>) {
        self.build_pick = match self.build_pick.as_ref() == Some(&pick) {
            true => None,
            false => Some(pick),
        };
        cx.notify();
    }

    /// A press on a fold stop opens its run, in place.
    fn build_open_run(&mut self, run: BuildOpen, cx: &mut Context<Self>) {
        self.build_open.insert(run);
        cx.notify();
    }

    /// The depot picker's field: it opens its list, or shuts it again.
    fn build_toggle_depots(&mut self, cx: &mut Context<Self>) {
        self.build_depots = !self.build_depots;
        cx.notify();
    }

    /// A pick in the depot picker opens that depot's own flow in Build,
    /// where it has one: the flow with no type, else its first.
    fn build_pick_depot(&mut self, depot: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.build_depots = false;
        let Some(to) = self.model.as_ref().and_then(|model| {
            let flows = &model.depot(depot)?.flows;
            let flow = flows
                .iter()
                .find(|flow| flow.flow_type.is_empty())
                .or_else(|| flows.first())?;
            Some(Selected::Flow(
                depot.to_string(),
                flow.name.clone(),
                flow.flow_type.clone(),
            ))
        }) else {
            return cx.notify();
        };
        self.select(to, window, cx);
    }

    /// The depot picker in Build's head, in the crumbs' place: the window's
    /// Select over the depots that have a flow to draw, its list under the
    /// field where it is open.
    pub(crate) fn build_depot_picker(
        &self,
        model: &Model,
        depot: &str,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let field = select_field("build depot", depot.to_string(), palette)
            .on_click(cx.listener(|this, _, _, cx| this.build_toggle_depots(cx)));
        let mut picker = div().relative().w(rems(7.5)).flex_none().child(field);
        if self.build_depots {
            let mut list = select_list("build depot list", palette);
            for listed in model.depots().iter().filter(|d| !d.flows.is_empty()) {
                let name = listed.name.clone();
                let at = format!("build depot {name}");
                list = list.child(
                    select_option(at, name == depot, palette)
                        .child(div().min_w_0().truncate().child(shorten(&name, 24)))
                        .on_click(cx.listener({
                            let name = name.clone();
                            move |this, _, window, cx| this.build_pick_depot(&name, window, cx)
                        })),
                );
            }
            picker = picker.child(deferred(
                div()
                    .id("build depots")
                    .absolute()
                    .top(px(36.))
                    .left_0()
                    .w(rems(9.))
                    .occlude()
                    .bg(palette.ground)
                    .rounded_md()
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        this.build_depots = false;
                        cx.notify();
                    }))
                    .child(list),
            ));
        }
        picker
    }

    /// The flow's pane in Build: the line's name, its track and, under the
    /// track, the depot's other flows. It says where the line is not read:
    /// on its way, refused, from a yard too old for it, or for a window that
    /// is not the operator's.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn flow_build(
        &self,
        model: &Model,
        depot: &str,
        name: &str,
        flow_type: &str,
        pane: f32,
        rem: f32,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let body = div()
            .id("flow build")
            .debug_selector(|| "flow build".to_string())
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.decision)
            .flex()
            .flex_col();
        let quiet = |at: &'static str, words: String| {
            body_quiet(div().debug_selector(move || at.to_string()), palette).child(words)
        };
        if model.line_unserved() {
            return body
                .child(quiet("build too old", model::LINE_TOO_OLD.to_string()))
                .into_any_element();
        }
        if !model.is_operator() {
            return body
                .child(quiet("build operator", "Build is the operator's.".into()))
                .into_any_element();
        }
        let Some(line) = model.line_read_for(depot) else {
            let words = match model.line_notice() {
                Some(notice) => notice.to_string(),
                None => "Reading the line…".to_string(),
            };
            return body.child(quiet("build reading", words)).into_any_element();
        };
        let Some(flow) = line
            .flows
            .iter()
            .find(|flow| flow.name == name && flow.flow_type == flow_type)
        else {
            let words = format!("The line has no flow {name}.");
            return body.child(quiet("build gone", words)).into_any_element();
        };

        let floor = build_floor(pane, rem);
        let key = model::line_flow_key(flow);
        let open: HashSet<String> = self
            .build_open
            .iter()
            .filter(|(at, which, _)| at == depot && *which == key)
            .map(|(_, _, stage)| stage.clone())
            .collect();
        let stops = model::build_stops(&flow.stages, build_room(pane, rem), &open);
        let folded = stops
            .iter()
            .filter(|stop| matches!(stop, BuildStop::Fold(_)))
            .count();
        let mut body = body.child(
            div()
                .px_4()
                .pt_4()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .debug_selector(|| "build name".to_string())
                        .text_size(rems(TYPE_QUESTION))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(shorten(&model::line_flow_heading(flow), 40)),
                )
                .child(
                    div()
                        .debug_selector(|| "build meta".to_string())
                        .text_size(rems(TYPE_META))
                        .text_color(palette.faint)
                        .child(model::build_meta(flow, folded)),
                ),
        );
        body = body.child(self.build_row(depot, flow, &key, &stops, floor, pane, rem, palette, cx));
        if !floor {
            body = body
                .child(div().flex_1().min_h(px(16.)))
                .child(self.build_others(model, depot, line, flow, palette, cx));
        }
        body.into_any_element()
    }

    /// The track: the stops across the pane, each a column of its disc and
    /// its words, the line under the discs, the words over the exits and the
    /// ways back and past as dashed curves with their words under it. Placed
    /// in pixels as the kit places it, in a row that scrolls sideways past
    /// the pane's edge where the stops do not fit at the least step.
    #[allow(clippy::too_many_arguments)]
    fn build_row(
        &self,
        depot: &str,
        flow: &LineFlow,
        key: &str,
        stops: &[BuildStop],
        floor: bool,
        pane: f32,
        rem: f32,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let scale = rem / 16.;
        let track = build_track(pane, rem, stops.len());
        let xs: Vec<f32> = (0..stops.len())
            .map(|at| track.left + at as f32 * track.step)
            .collect();
        // The disc's centre stands below the words that may stand over the
        // exits; the stage's words below it, and the curves below those.
        let ty = EXIT_ABOVE + 4.;
        let labels = (NAME_BELOW + 20. + 18.) * scale;
        let curve_top = ty + BUILD_DISC / 2. + labels + 26.;
        let room = (track.step - 12.).min(140.);
        let mono = select::mono(cx);
        let (exits, ways) = model::build_routes(&flow.stages, stops);

        // The curves' rooms: the span from stop to stop, or the words
        // under it where they are wider, so that no two run over another.
        let curves: Vec<(f32, f32, f32, String)> = ways
            .iter()
            .map(|way| {
                let (from, to) = (xs[way.from], xs[way.to]);
                let words = shorten(&way.words, 36);
                (
                    from,
                    to,
                    words.chars().count() as f32 * META_CHAR * scale,
                    words,
                )
            })
            .collect();
        let rooms: Vec<(f32, f32)> = curves
            .iter()
            .map(|(from, to, wide, _)| {
                let mid = (from + to) / 2.;
                (
                    from.min(*to).min(mid - wide / 2.),
                    from.max(*to).max(mid + wide / 2.),
                )
            })
            .collect();
        let levels = build_levels(&rooms);
        let deepest = levels.iter().copied().max().map_or(0, |level| level + 1);
        let below = match deepest {
            0 => 16.,
            deepest => 26. + 4. + 16. * scale + (deepest - 1) as f32 * BUILD_LEVEL + 16.,
        };
        let height = curve_top + below;

        let mut inner = div()
            .relative()
            .flex_none()
            .w(px(track.width))
            .h(px(height))
            .debug_selector(|| "build track".to_string());

        // The line under the discs, and the curves under it.
        let geometry: Vec<(f32, f32, f32)> = curves
            .iter()
            .zip(&levels)
            .map(|((from, to, _, _), level)| {
                (
                    *from,
                    *to,
                    curve_top + CURVE_STUB + CURVE_CORNER + *level as f32 * BUILD_LEVEL,
                )
            })
            .collect();
        inner = inner.child(
            canvas(|_, _, _| (), {
                let line = (xs.first().copied(), xs.last().copied());
                let (strong, curve) = (palette.strong, palette.curve());
                move |bounds, _, window, _| {
                    paint_track(
                        bounds.origin,
                        line,
                        ty,
                        curve_top,
                        &geometry,
                        strong,
                        curve,
                        window,
                    )
                }
            })
            .absolute()
            .top_0()
            .left_0()
            .w(px(track.width))
            .h(px(height)),
        );

        for (at, stop) in stops.iter().enumerate() {
            inner = inner.child(match stop {
                BuildStop::Stage(place) => self.build_stage_column(
                    depot,
                    flow,
                    &flow.stages[*place],
                    (xs[at], ty, room, track.step),
                    mono.clone(),
                    palette,
                    rem,
                    cx,
                ),
                BuildStop::Fold(run) => self.build_fold_column(
                    depot,
                    key,
                    flow,
                    run,
                    (xs[at], ty, room, track.step),
                    palette,
                    rem,
                    cx,
                ),
            });
        }
        // The words over the exits that go straight on.
        for exit in &exits {
            let mid = (xs[exit.from] + xs[exit.from + 1]) / 2.;
            let word = shorten(&exit.word, 16);
            inner = inner.child(centred(
                mid,
                ty - EXIT_ABOVE,
                120.,
                palette.faint,
                TYPE_META,
                true,
                word,
            ));
        }
        // The words under the curves.
        for ((from, to, wide, words), level) in curves.iter().zip(&levels) {
            let top = curve_top + CURVE_STUB + CURVE_CORNER + *level as f32 * BUILD_LEVEL + 4.;
            let mid = (from + to) / 2.;
            inner = inner.child(centred(
                mid,
                top,
                wide + 8.,
                palette.faint,
                TYPE_META,
                false,
                words.clone(),
            ));
        }

        let mut scroll = div()
            .id("build row")
            .debug_selector(|| "build row".to_string())
            .w_full()
            .flex_none()
            .overflow_x_scroll()
            .child(inner);
        scroll.style().restrict_scroll_to_axis = Some(true);
        // Where the track runs on past the pane, a › at its edge says so, as
        // the flow's strip and the Line window's track do.
        let more = track.width > pane + 1.;
        div()
            .relative()
            .pt(px(match floor {
                true => 8.,
                false => 24.,
            }))
            .child(scroll)
            .when(more, |el| {
                el.child(
                    div()
                        .debug_selector(|| "build more".to_string())
                        .absolute()
                        .right_0()
                        .top(px(match floor {
                            true => 8.,
                            false => 24.,
                        } + ty
                            - 10.))
                        .px_2()
                        .bg(palette.ground)
                        .text_size(rems(TYPE_META))
                        .text_color(palette.faint)
                        .child("›"),
                )
            })
    }

    /// One stage's column on the track: its disc, with its runner's glyph,
    /// and its name and who works it under it, set where the track puts it.
    #[allow(clippy::too_many_arguments)]
    fn build_stage_column(
        &self,
        depot: &str,
        flow: &LineFlow,
        stage: &LineStage,
        at: (f32, f32, f32, f32),
        mono: Option<SharedString>,
        palette: Palette,
        rem: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (x, ty, room, step) = at;
        let pick = BuildPick {
            depot: depot.to_string(),
            flow: flow.name.clone(),
            flow_type: flow.flow_type.clone(),
            stage: stage.stage.clone(),
        };
        let picked = self.build_pick.as_ref() == Some(&pick);
        let (who, code) = model::build_who(stage);
        let name = stage.stage.clone();
        let tint = match picked {
            true => palette.text_accent,
            false => palette.faint,
        };
        let glyph: Option<AnyElement> = match model::line_who(stage) {
            "agents" => Some(bot_glyph(GLYPH, tint).into_any_element()),
            "script" => Some(terminal_glyph_at(GLYPH, tint).into_any_element()),
            "people" => Some(person_glyph(GLYPH, tint).into_any_element()),
            _ => None,
        };
        let who_budget = build_who_budget(step, rem);
        let mut who_words = div()
            .debug_selector({
                let name = name.clone();
                move || format!("build who {name}")
            })
            .text_size(rems(match code {
                true => TYPE_CODE,
                false => TYPE_BODY,
            }))
            .text_color(palette.faint)
            .whitespace_nowrap()
            .child(shorten(&who, who_budget));
        if let (true, Some(mono)) = (code, mono) {
            who_words = who_words.font_family(mono);
        }
        let disc = div()
            .id(SharedString::from(format!("build stage {name}")))
            .debug_selector({
                let name = name.clone();
                move || format!("build stage {name}")
            })
            .size(px(BUILD_DISC))
            .flex_none()
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .when(!picked, |el| {
                el.border_1()
                    .border_color(palette.strong)
                    .bg(palette.raised)
                    .hover(|style| style.bg(palette.hover))
            })
            .when(picked, |el| {
                el.border_2()
                    .border_color(palette.accent)
                    .bg(palette.picked())
            })
            .children(glyph)
            .on_click(cx.listener(move |this, _, _, cx| this.build_pick_stage(pick.clone(), cx)));
        column(x, ty, room)
            .child(disc)
            .child(
                div()
                    .debug_selector({
                        let name = name.clone();
                        move || format!("build name {name}")
                    })
                    .mt(px(NAME_BELOW))
                    .text_size(rems(TYPE_TITLE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(match picked {
                        true => palette.text_accent,
                        false => palette.text,
                    })
                    .whitespace_nowrap()
                    .child(shorten(&name, build_name_budget(step, rem))),
            )
            .child(who_words)
            .into_any_element()
    }

    /// A fold stop's column: the stop, carrying how many stages it folds,
    /// and their names under it. A press opens the run in place.
    #[allow(clippy::too_many_arguments)]
    fn build_fold_column(
        &self,
        depot: &str,
        key: &str,
        flow: &LineFlow,
        run: &std::ops::Range<usize>,
        at: (f32, f32, f32, f32),
        palette: Palette,
        rem: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (x, ty, room, step) = at;
        let names: Vec<&str> = flow.stages[run.clone()]
            .iter()
            .map(|stage| stage.stage.as_str())
            .collect();
        let first = names[0].to_string();
        let opens = (depot.to_string(), key.to_string(), first.clone());
        let stop = div()
            .id(SharedString::from(format!("build fold {first}")))
            .debug_selector({
                let first = first.clone();
                move || format!("build fold {first}")
            })
            .w(px(BUILD_FOLD))
            .h(px(BUILD_DISC))
            .flex_none()
            .rounded_full()
            .border_1()
            .border_color(palette.strong)
            .bg(palette.raised)
            .flex()
            .items_center()
            .justify_center()
            .gap_1()
            .cursor_pointer()
            .hover(|style| style.bg(palette.hover))
            .on_click(cx.listener(move |this, _, _, cx| this.build_open_run(opens.clone(), cx)))
            .child(
                div()
                    .text_size(rems(TYPE_TITLE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(names.len().to_string()),
            )
            .child(
                div()
                    .text_size(rems(TYPE_META))
                    .text_color(palette.faint)
                    .child("›"),
            );
        column(x, ty, room)
            .child(stop)
            .child(
                div()
                    .debug_selector({
                        let first = first.clone();
                        move || format!("build fold names {first}")
                    })
                    .mt(px(NAME_BELOW))
                    .text_size(rems(TYPE_BODY))
                    .text_color(palette.faint)
                    .text_center()
                    // Two lines, since nothing stands under it but these.
                    .child(shorten(
                        &model::build_fold_words(&names),
                        2 * build_who_budget(step, rem),
                    )),
            )
            .into_any_element()
    }

    /// Under the track, "Other flows in <depot>": a section head with how
    /// many, then each other flow of the line's read as a row, its name, its
    /// stages as a route strip no bead stands on, and what it is, with a
    /// Build that opens it where the timetable lists it too.
    fn build_others(
        &self,
        model: &Model,
        depot: &str,
        line: &crate::api::Line,
        open: &LineFlow,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let others: Vec<&LineFlow> = line
            .flows
            .iter()
            .filter(|flow| !(flow.name == open.name && flow.flow_type == open.flow_type))
            .collect();
        let mut section = div()
            .debug_selector(|| "build others".to_string())
            .mx_4()
            .mb_4()
            .pt_3()
            .border_t_1()
            .border_color(palette.line)
            .flex()
            .flex_col()
            .child(
                div()
                    .min_h(px(32.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .debug_selector(|| "build others head".to_string())
                            .text_size(rems(TYPE_SECTION))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("Other flows in {depot}")),
                    )
                    .child(
                        div()
                            .text_size(rems(TYPE_META))
                            .text_color(palette.faint)
                            .child(match others.len() {
                                0 => "none".to_string(),
                                1 => "1 flow".to_string(),
                                n => format!("{n} flows"),
                            }),
                    ),
            );
        for other in others {
            let heading = model::line_flow_heading(other);
            let to = Selected::Flow(
                depot.to_string(),
                other.name.clone(),
                other.flow_type.clone(),
            );
            let openable = model.flow(depot, &other.name, &other.flow_type).is_some();
            let names: Vec<&str> = other
                .stages
                .iter()
                .map(|stage| stage.stage.as_str())
                .collect();
            let strip = Self::stage_strip(&names, None, &heading, palette, "build");
            section = section.child(
                div()
                    .debug_selector({
                        let heading = heading.clone();
                        move || format!("build other {heading}")
                    })
                    .py_2()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_x_4()
                    .gap_y_1()
                    .child(
                        div()
                            .flex_none()
                            .text_size(rems(TYPE_SECTION))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(shorten(&heading, 24)),
                    )
                    // The strip asks for room of its own, so that a pane too
                    // narrow for the row's words beside it wraps them under
                    // it and leaves it whole.
                    .child(div().flex_1().min_w(px(STRIP_MIN)).child(strip))
                    .child(
                        div()
                            .flex_none()
                            .text_size(rems(TYPE_META))
                            .text_color(palette.faint)
                            .child(model::build_meta(other, 0)),
                    )
                    .when(openable, |el| {
                        el.child(
                            small_button("Build".to_string(), palette)
                                .id(SharedString::from(format!("build open {heading}")))
                                .debug_selector({
                                    let heading = heading.clone();
                                    move || format!("build open {heading}")
                                })
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.select(to.clone(), window, cx)
                                })),
                        )
                    }),
            );
        }
        section
    }
}

/// A line of Build's pane that says where the line is not drawn: quiet, in
/// no red, and set in the pane's body padding.
fn body_quiet(el: gpui::Div, palette: Palette) -> gpui::Div {
    el.p_4().text_color(palette.faint)
}

/// A stop's column on the track: as wide as its words may be, centred on
/// `x`, from `ty` less the disc's half. Its parts stand centred in it.
fn column(x: f32, ty: f32, room: f32) -> gpui::Div {
    div()
        .absolute()
        .left(px(x - room / 2.))
        .top(px(ty - BUILD_DISC / 2.))
        .w(px(room))
        .flex()
        .flex_col()
        .items_center()
}

/// Words centred on `x` at `top`, in a box `wide` across: the words over an
/// exit, and under a curve. `bold` is the exit's.
fn centred(
    x: f32,
    top: f32,
    wide: f32,
    color: Rgba,
    size: f32,
    bold: bool,
    words: String,
) -> gpui::Div {
    div()
        .absolute()
        .left(px(x - wide / 2.))
        .top(px(top))
        .w(px(wide))
        .flex()
        .justify_center()
        .text_size(rems(size))
        .text_color(color)
        .when(bold, |el| el.font_weight(FontWeight::SEMIBOLD))
        .whitespace_nowrap()
        .child(words)
}

/// Paints the track's line, from the first stop's centre to the last's, and
/// each curve: a dashed stroke down from under a stop's words, round a
/// corner, along under the track and up to the stop it reaches, with an
/// arrowhead there. The dashes are the gear's call, `dash_array`, at the
/// kit's five and four.
#[allow(clippy::too_many_arguments)]
fn paint_track(
    origin: gpui::Point<gpui::Pixels>,
    line: (Option<f32>, Option<f32>),
    ty: f32,
    top: f32,
    curves: &[(f32, f32, f32)],
    strong: Rgba,
    curve: Rgba,
    window: &mut Window,
) {
    let at = |x: f32, y: f32| gpui::point(origin.x + px(x), origin.y + px(y));
    if let (Some(first), Some(last)) = line {
        let mut track = gpui::PathBuilder::stroke(px(2.));
        track.move_to(at(first, ty));
        track.line_to(at(last, ty));
        if let Ok(path) = track.build() {
            window.paint_path(path, strong);
        }
    }
    let dashes = [px(5.), px(4.)];
    let radii = gpui::point(px(CURVE_CORNER), px(CURVE_CORNER));
    for &(from, to, run) in curves {
        // Left of its start the curve turns clockwise, right of it the
        // other way, down and then up.
        let turn = to < from;
        let sign = if turn { -1. } else { 1. };
        let mut way = gpui::PathBuilder::stroke(px(1.5)).dash_array(&dashes);
        way.move_to(at(from, top));
        way.line_to(at(from, run - CURVE_CORNER));
        way.arc_to(
            radii,
            px(0.),
            false,
            turn,
            at(from + sign * CURVE_CORNER, run),
        );
        way.line_to(at(to - sign * CURVE_CORNER, run));
        way.arc_to(radii, px(0.), false, turn, at(to, run - CURVE_CORNER));
        way.line_to(at(to, top));
        if let Ok(path) = way.build() {
            window.paint_path(path, curve);
        }
        let mut head = gpui::PathBuilder::stroke(px(1.5));
        head.move_to(at(to - 6., top + 4.));
        head.line_to(at(to, top - 3.));
        head.line_to(at(to + 6., top + 4.));
        if let Ok(path) = head.build() {
            window.paint_path(path, curve);
        }
    }
}
