//! The small pieces the window draws with: its glyphs, the band of its
//! top, its buttons, its field, its segments, its checkboxes and its
//! selects.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, Div, Entity, FontWeight, MouseButton,
    MouseDownEvent, Pixels, Rgba, ScrollHandle, SharedString, Stateful, Window, anchored, deferred,
    div, point, prelude::*, px, relative, rems,
};

use super::Footplate;
use super::metrics::SELECT_CHOICE;
use crate::input::Line;
use crate::model::Outcome;
use crate::theme::{Palette, TYPE_META};

/// A rail glyph's canvas: 28 pixels, drawn from the mock's geometry
/// (docs/design/2026-10-16-footplate-zj5f-rail-mock.html), a 24-grid with
/// its strokes, scaled to the canvas. Fixed pixels, not rems, as the
/// labels under the glyphs are: the rail keeps its size whatever the
/// text.
pub(crate) fn glyph_canvas(
    paint: impl Fn(gpui::Point<Pixels>, f32, &mut Window) + 'static,
) -> impl IntoElement {
    glyph_canvas_at(28., paint)
}

/// A glyph's canvas at `size` pixels, its 24-grid scaled to it.
fn glyph_canvas_at(
    size: f32,
    paint: impl Fn(gpui::Point<Pixels>, f32, &mut Window) + 'static,
) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            paint(bounds.origin, f32::from(bounds.size.width) / 24., window);
        },
    )
    .size(px(size))
    .flex_none()
}

/// Joined straight lines through `points` on `path`, in the grid.
fn glyph_poly(path: &mut gpui::PathBuilder, o: gpui::Point<Pixels>, s: f32, points: &[(f32, f32)]) {
    let at = |x: f32, y: f32| gpui::point(o.x + px(x * s), o.y + px(y * s));
    if let Some(&(x, y)) = points.first() {
        path.move_to(at(x, y));
    }
    for &(x, y) in &points[1.min(points.len())..] {
        path.line_to(at(x, y));
    }
}

/// A clockwise arc of radius `r` on `path` from where it stands to
/// (`x`, `y`), in the grid.
fn glyph_arc(path: &mut gpui::PathBuilder, o: gpui::Point<Pixels>, s: f32, r: f32, x: f32, y: f32) {
    let at = gpui::point(o.x + px(x * s), o.y + px(y * s));
    path.arc_to(gpui::point(px(r * s), px(r * s)), px(0.), false, true, at);
}

/// A dealt with ask's mark, first on its history row: Lucide's glyph for
/// its outcome (the design system's icon set, which allows no unicode
/// character as an icon), drawn from Lucide's 24-grid paths at its
/// stroke, at `size` pixels: `check` approved, `message-square` words or a
/// secret given, `undo-2` taken back, `clock` put aside (Later: it can
/// still be answered), `x` declined.
pub(crate) fn outcome_glyph(outcome: Outcome, size: f32, color: Rgba) -> impl IntoElement {
    glyph_canvas_at(size, move |o, s, window| {
        let mut path = gpui::PathBuilder::stroke(px(2. * s));
        match outcome {
            Outcome::Approved => glyph_poly(&mut path, o, s, &[(20., 6.), (9., 17.), (4., 12.)]),
            Outcome::Declined => {
                glyph_line(&mut path, o, s, 18., 6., 6., 18.);
                glyph_line(&mut path, o, s, 6., 6., 18., 18.);
            }
            Outcome::TakenBack => {
                glyph_poly(&mut path, o, s, &[(9., 14.), (4., 9.), (9., 4.)]);
                glyph_poly(&mut path, o, s, &[(4., 9.), (14.5, 9.)]);
                glyph_arc(&mut path, o, s, 5.5, 20., 14.5);
                glyph_arc(&mut path, o, s, 5.5, 14.5, 20.);
                path.line_to(gpui::point(o.x + px(11. * s), o.y + px(20. * s)));
            }
            Outcome::PutAside => {
                glyph_circle(&mut path, o, s, 12., 12., 10.);
                glyph_poly(&mut path, o, s, &[(12., 6.), (12., 12.), (16., 14.)]);
            }
            Outcome::Words => {
                glyph_poly(&mut path, o, s, &[(21., 5.), (21., 15.)]);
                glyph_arc(&mut path, o, s, 2., 19., 17.);
                path.line_to(gpui::point(o.x + px(7. * s), o.y + px(17. * s)));
                path.line_to(gpui::point(o.x + px(3. * s), o.y + px(21. * s)));
                path.line_to(gpui::point(o.x + px(3. * s), o.y + px(5. * s)));
                glyph_arc(&mut path, o, s, 2., 5., 3.);
                path.line_to(gpui::point(o.x + px(19. * s), o.y + px(3. * s)));
                glyph_arc(&mut path, o, s, 2., 21., 5.);
            }
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    })
}

/// A straight line on `path`, in the mock's grid: `o` is the glyph's
/// origin, `s` the grid's scale into it.
pub(crate) fn glyph_line(
    path: &mut gpui::PathBuilder,
    o: gpui::Point<Pixels>,
    s: f32,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
) {
    let at = |x: f32, y: f32| gpui::point(o.x + px(x * s), o.y + px(y * s));
    path.move_to(at(x1, y1));
    path.line_to(at(x2, y2));
}

/// A circle on `path`, stroked or filled as the path is: two half arcs.
pub(crate) fn glyph_circle(
    path: &mut gpui::PathBuilder,
    o: gpui::Point<Pixels>,
    s: f32,
    cx: f32,
    cy: f32,
    r: f32,
) {
    let at = |x: f32, y: f32| gpui::point(o.x + px(x * s), o.y + px(y * s));
    let radii = gpui::point(px(r * s), px(r * s));
    path.move_to(at(cx - r, cy));
    path.arc_to(radii, px(0.), false, true, at(cx + r, cy));
    path.arc_to(radii, px(0.), false, true, at(cx - r, cy));
}

/// The kit's track glyph: two rails with three sleepers, the
/// timetable's. Its strokes are the track-icon asset's (two rails 10
/// apart, three sleepers, 24 by 24).
pub(crate) fn track_glyph(color: Rgba) -> impl IntoElement {
    track_glyph_at(28., color)
}

/// The track glyph at `size` pixels: Build's Linked yard tile draws it at a
/// tile glyph's size, beside the agents' and the script's.
pub(crate) fn track_glyph_at(size: f32, color: Rgba) -> impl IntoElement {
    glyph_canvas_at(size, move |o, s, window| {
        let mut rails = gpui::PathBuilder::stroke(px(2. * s));
        glyph_line(&mut rails, o, s, 7., 1.5, 7., 22.5);
        glyph_line(&mut rails, o, s, 17., 1.5, 17., 22.5);
        if let Ok(path) = rails.build() {
            window.paint_path(path, color);
        }
        let mut sleepers = gpui::PathBuilder::stroke(px(3. * s));
        for y in [5.5, 12., 18.5] {
            glyph_line(&mut sleepers, o, s, 4.5, y, 19.5, y);
        }
        if let Ok(path) = sleepers.build() {
            window.paint_path(path, color);
        }
    })
}

/// A signal lamp on its post: chat's glyph, the signal that talks.
pub(crate) fn lamp_glyph(color: Rgba) -> impl IntoElement {
    glyph_canvas(move |o, s, window| {
        let mut path = gpui::PathBuilder::stroke(px(2. * s));
        glyph_line(&mut path, o, s, 12., 21., 12., 13.);
        glyph_circle(&mut path, o, s, 12., 7., 4.);
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    })
}

/// A semaphore arm, diagonal on its post: decisions' glyph, stop or go.
pub(crate) fn semaphore_glyph(color: Rgba) -> impl IntoElement {
    glyph_canvas(move |o, s, window| {
        let mut path = gpui::PathBuilder::stroke(px(2. * s));
        glyph_line(&mut path, o, s, 6., 21., 6., 4.);
        glyph_line(&mut path, o, s, 6., 5., 17., 11.);
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
        let mut pivot = gpui::PathBuilder::fill();
        glyph_circle(&mut pivot, o, s, 6., 4., 1.4);
        pivot.close();
        if let Ok(path) = pivot.build() {
            window.paint_path(path, color);
        }
    })
}

/// The settings' gear: a hub with a dashed ring for teeth, in the mock's
/// stroke.
pub(crate) fn gear_glyph(color: Rgba) -> impl IntoElement {
    glyph_canvas(move |o, s, window| {
        let mut hub = gpui::PathBuilder::stroke(px(2. * s));
        glyph_circle(&mut hub, o, s, 12., 12., 3.2);
        if let Ok(path) = hub.build() {
            window.paint_path(path, color);
        }
        let dashes = [px(3.2 * s), px(2.6 * s)];
        let mut teeth = gpui::PathBuilder::stroke(px(2. * s)).dash_array(&dashes);
        glyph_circle(&mut teeth, o, s, 12., 12., 7.);
        if let Ok(path) = teeth.build() {
            window.paint_path(path, color);
        }
    })
}

/// The terminal: Octicons', a rounded square holding a ">" prompt
/// and an underscore, on the mock's grid. The conversation header's
/// screen control; no icon font is loaded for the one glyph.
pub(crate) fn terminal_glyph(color: Rgba) -> impl IntoElement {
    terminal_glyph_at(28., color)
}

/// [`terminal_glyph`] at `size` pixels: the one Build's disc draws for a
/// stage a script serves.
pub(crate) fn terminal_glyph_at(size: f32, color: Rgba) -> impl IntoElement {
    glyph_canvas_at(size, move |o, s, window| {
        let mut path = gpui::PathBuilder::stroke(px(2. * s));
        // The rounded square, drawn clockwise from the top edge: the
        // corner arcs join the straight sides.
        let at = |x: f32, y: f32| gpui::point(o.x + px(x * s), o.y + px(y * s));
        let radii = gpui::point(px(4. * s), px(4. * s));
        path.move_to(at(7., 3.));
        path.line_to(at(17., 3.));
        path.arc_to(radii, px(0.), false, true, at(21., 7.));
        path.line_to(at(21., 17.));
        path.arc_to(radii, px(0.), false, true, at(17., 21.));
        path.line_to(at(7., 21.));
        path.arc_to(radii, px(0.), false, true, at(3., 17.));
        path.line_to(at(3., 7.));
        path.arc_to(radii, px(0.), false, true, at(7., 3.));
        path.close();
        glyph_line(&mut path, o, s, 9., 8.5, 12.5, 12.);
        glyph_line(&mut path, o, s, 12.5, 12., 9., 15.5);
        glyph_line(&mut path, o, s, 8., 17.5, 16., 17.5);
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    })
}

/// Lucide's bot, the face with its antenna and its two eyes, drawn from
/// Lucide's 24-grid paths at its stroke, at `size` pixels: Build's glyph for
/// a stage a herdr group serves, an agent.
pub(crate) fn bot_glyph(size: f32, color: Rgba) -> impl IntoElement {
    glyph_canvas_at(size, move |o, s, window| {
        let mut path = gpui::PathBuilder::stroke(px(2. * s));
        // The antenna, then the head, drawn clockwise from the top edge:
        // the corner arcs join the straight sides.
        glyph_poly(&mut path, o, s, &[(12., 8.), (12., 4.), (8., 4.)]);
        glyph_poly(&mut path, o, s, &[(6., 8.), (18., 8.)]);
        glyph_arc(&mut path, o, s, 2., 20., 10.);
        glyph_poly(&mut path, o, s, &[(20., 10.), (20., 18.)]);
        glyph_arc(&mut path, o, s, 2., 18., 20.);
        glyph_poly(&mut path, o, s, &[(18., 20.), (6., 20.)]);
        glyph_arc(&mut path, o, s, 2., 4., 18.);
        glyph_poly(&mut path, o, s, &[(4., 18.), (4., 10.)]);
        glyph_arc(&mut path, o, s, 2., 6., 8.);
        path.close();
        // The ears and the eyes.
        glyph_line(&mut path, o, s, 2., 14., 4., 14.);
        glyph_line(&mut path, o, s, 20., 14., 22., 14.);
        glyph_line(&mut path, o, s, 15., 13., 15., 15.);
        glyph_line(&mut path, o, s, 9., 13., 9., 15.);
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    })
}

/// Lucide's user, a head over shoulders, drawn from Lucide's 24-grid paths
/// at its stroke, at `size` pixels: Build's glyph for a stage a manual group
/// serves, a person.
pub(crate) fn person_glyph(size: f32, color: Rgba) -> impl IntoElement {
    glyph_canvas_at(size, move |o, s, window| {
        let mut path = gpui::PathBuilder::stroke(px(2. * s));
        // The shoulders, from the right foot up, over and down to the left:
        // the corners turn the other way to the head's, counter-clockwise.
        let at = |x: f32, y: f32| gpui::point(o.x + px(x * s), o.y + px(y * s));
        let corner = gpui::point(px(4. * s), px(4. * s));
        path.move_to(at(19., 21.));
        path.line_to(at(19., 19.));
        path.arc_to(corner, px(0.), false, false, at(15., 15.));
        path.line_to(at(9., 15.));
        path.arc_to(corner, px(0.), false, false, at(5., 19.));
        path.line_to(at(5., 21.));
        glyph_circle(&mut path, o, s, 12., 7., 4.);
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    })
}

/// Lucide's file-text: the page with its folded corner and two lines,
/// drawn from Lucide's 24-grid paths at its stroke, at `size` pixels.
/// The conversation head's Context button; no icon font is loaded for
/// the one glyph.
pub(crate) fn file_glyph(size: f32, color: Rgba) -> impl IntoElement {
    glyph_canvas_at(size, move |o, s, window| {
        let mut path = gpui::PathBuilder::stroke(px(2. * s));
        // The page, drawn clockwise from the fold's top: the corner
        // arcs join the straight sides, and the last side closes at the
        // fold.
        glyph_poly(&mut path, o, s, &[(15., 2.), (6., 2.)]);
        glyph_arc(&mut path, o, s, 2., 4., 4.);
        glyph_poly(&mut path, o, s, &[(4., 4.), (4., 20.)]);
        glyph_arc(&mut path, o, s, 2., 6., 22.);
        glyph_poly(&mut path, o, s, &[(6., 22.), (18., 22.)]);
        glyph_arc(&mut path, o, s, 2., 20., 20.);
        glyph_poly(&mut path, o, s, &[(20., 20.), (20., 7.), (15., 2.)]);
        // The folded corner and the two lines of text.
        glyph_poly(&mut path, o, s, &[(14., 2.), (14., 6.)]);
        glyph_arc(&mut path, o, s, 2., 16., 8.);
        glyph_poly(&mut path, o, s, &[(16., 8.), (20., 8.)]);
        glyph_line(&mut path, o, s, 10., 13., 14., 13.);
        glyph_line(&mut path, o, s, 10., 17., 14., 17.);
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    })
}

/// Lucide's plus, the "+" of Build's track, at `size` pixels: its two
/// strokes at the kit's weight of 2.25 on the 24 grid.
pub(crate) fn plus_glyph(size: f32, color: Rgba) -> impl IntoElement {
    glyph_canvas_at(size, move |o, s, window| {
        let mut path = gpui::PathBuilder::stroke(px(2.25 * s));
        glyph_line(&mut path, o, s, 5., 12., 19., 12.);
        glyph_line(&mut path, o, s, 12., 5., 12., 19.);
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    })
}

/// The window's top band, where the content reaches up into the title bar
/// and the traffic lights stand over the rail's top: `top` pixels high, with
/// the hairline at its foot. The rail, the list's head and the settings'
/// sheet each start with one, side by side, so the hairline is one line from
/// the window's left edge across all of them, and no line of theirs runs
/// down through the band, under the lights. It is a least height: the words
/// in it, at the larger text sizes, make it taller.
pub(crate) fn band(top: f32, palette: Palette) -> Div {
    div()
        .flex_none()
        .w_full()
        .min_h(px(top))
        .border_b_1()
        .border_color(palette.line)
}

/// A card standing over the window, as the About card and the Feedback form
/// do: `rows` in a card of the kit's popover shadow, centred, over an overlay
/// of the whole window that takes the mouse, so that a click outside the card
/// is `shut`'s and no click on what stands under it. Where the content
/// reaches up into the title bar (`top` pixels) the overlay starts under that
/// strip, which stays the window's handle: a drag there still moves it. The
/// overlay is found by `name`, and the card by `name card`.
pub(crate) fn card_layer(
    name: &'static str,
    top: f32,
    palette: Palette,
    shut: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    rows: Vec<AnyElement>,
) -> impl IntoElement {
    let card = format!("{name} card");
    div()
        .id(SharedString::from(format!("{name} overlay")))
        .debug_selector(move || name.to_string())
        // A click outside the card shuts it and is no click on what
        // stands under it.
        .block_mouse_except_scroll()
        .absolute()
        .top(px(top))
        .left(px(0.))
        .right(px(0.))
        .bottom(px(0.))
        .flex()
        .items_center()
        .justify_center()
        .on_click(shut)
        .child(
            div()
                .id(SharedString::from(card.clone()))
                .debug_selector(move || card.clone())
                .w(rems(28.))
                .max_w(relative(0.9))
                .rounded_lg()
                .border_1()
                .border_color(palette.line)
                .bg(palette.raised)
                // The kit's popover shadow, as the bar of reactions
                // has it: the card floats over the conversation's
                // lines, which it does not cover.
                .shadow(vec![gpui::BoxShadow {
                    color: palette.shadow.into(),
                    offset: gpui::point(px(0.), px(6.)),
                    blur_radius: px(20.),
                    spread_radius: px(0.),
                    inset: false,
                }])
                .p_4()
                .flex()
                .flex_col()
                .gap_3()
                .on_click(|_, _, cx| cx.stop_propagation())
                .children(rows),
        )
}

/// The quiet button: words that take a click, without the border. The
/// status row at the list's head ends in one, in the title bar's strip, so
/// it stands at its words' height and not the control's: any taller and the
/// band stands past the strip. The hover's ground is what says so, with the
/// words in the text colour. Pressed takes no step: gpui styles one only on
/// an element with an id, and this helper names none.
pub(crate) fn quiet_button(text: String, palette: Palette) -> Div {
    div()
        .px_2()
        .rounded_md()
        .text_size(rems(0.8))
        .font_weight(FontWeight::MEDIUM)
        .text_color(palette.faint)
        .cursor_pointer()
        .hover(|style| style.bg(palette.hover).text_color(palette.text))
        .child(text)
}

/// Why Send does nothing while the yard is reconnecting, beside the
/// control that sends: the draft stays as typed, and goes on Enter once
/// the yard answers.
pub(crate) fn send_held(palette: Palette) -> impl IntoElement {
    div()
        .debug_selector(|| "send held".to_string())
        .text_xs()
        .text_color(palette.faint)
        .child("sends when the yard answers")
}

/// The secondary button at the card's smaller padding: Later and
/// Decline beside the send button, with their keys, and the small bordered
/// controls everywhere else. Raised, with the strong border and the text
/// colour. Pressed takes no step: gpui styles one only on an element with
/// an id, and this helper names none.
pub(crate) fn small_button(text: String, palette: Palette) -> Div {
    div()
        .min_h(px(32.))
        .flex()
        .items_center()
        .justify_center()
        .px_2()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(palette.strong)
        .bg(palette.raised)
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .text_color(palette.text)
        .cursor_pointer()
        .hover(|style| style.bg(palette.hover))
        .child(text)
}

/// A control that is a word and no button, for what acts on the text it
/// stands beside: the link colour in the meta role, with a pointer, as the
/// run block's `Copy` is. `id` names it and the test finds it by that name.
pub(crate) fn link_word(id: String, label: String, palette: Palette) -> Stateful<Div> {
    div()
        .id(SharedString::from(id.clone()))
        .debug_selector(move || id.clone())
        .flex_none()
        .text_size(rems(TYPE_META))
        .text_color(palette.link)
        .cursor_pointer()
        .child(label)
}

/// "? all keys", which opens the cheatsheet of the open view's keys:
/// the hint where keys are listed in prose, and where `?` is the
/// line's text. It takes its size from where it stands. `id` names
/// the place, one per hint, and the test finds it by that name: two
/// hints can stand at once, as the switcher's does over a card's.
pub(crate) fn keys_hint(
    id: &'static str,
    palette: Palette,
    cx: &mut Context<Footplate>,
) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .text_color(palette.link)
        .cursor_pointer()
        .on_click(cx.listener(|this, _, _, cx| this.toggle_keys(cx)))
        .child("? all keys")
}

/// The row of keys under a card: its `keys` in words, a dot, and the
/// cheatsheet's hint (`keys_hint`, named `hint`). A card that carries each
/// key on its control lists none, and its hint stands alone. `words` names
/// the words' bounds for a test, as `hint` names the hint's.
pub(crate) fn keys_row(
    keys: String,
    words: &'static str,
    hint: &'static str,
    palette: Palette,
    cx: &mut Context<Footplate>,
) -> Div {
    let prose = !keys.is_empty();
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_baseline()
        .gap_1()
        .text_xs()
        .text_color(palette.faint)
        .children(prose.then(|| {
            div()
                .debug_selector(move || words.to_string())
                // gpui measures a text it has no width for as its whole line,
                // and a flex item does not shrink under what it measures: with
                // no bound the words keep that width, the row wraps between its
                // items, and a long line runs past the card's edge. No flex_1
                // with it, which would spread the row and push the hint to the
                // right edge.
                .min_w_0()
                .child(keys)
        }))
        .children(prose.then(|| div().child("·")))
        .child(keys_hint(hint, palette, cx))
}

/// One segment of a segmented control: the choice `label`, filled with
/// the accent where it is chosen, quiet text otherwise. The caller joins
/// the segments with [`segmented`] and puts the clicks on them.
pub(crate) fn segment(label: String, chosen: bool, palette: Palette) -> Div {
    div()
        .px_3()
        .py_1()
        .text_sm()
        .cursor_pointer()
        .when(chosen, |el| {
            el.bg(palette.accent)
                .text_color(palette.on_accent)
                .font_weight(FontWeight::SEMIBOLD)
        })
        .when(!chosen, |el| {
            el.text_color(palette.faint)
                .hover(|style| style.bg(palette.hover).text_color(palette.text))
        })
        .child(label)
}

/// Joins `segments` into one segmented control: a single bordered row
/// with a hairline between each two, rounded at its ends.
pub(crate) fn segmented(segments: Vec<gpui::Stateful<Div>>, palette: Palette) -> Div {
    let mut row = div()
        .flex()
        .rounded_md()
        .border_1()
        .border_color(palette.line)
        .overflow_hidden();
    for (at, segment) in segments.into_iter().enumerate() {
        row = row.child(segment.when(at > 0, |el| el.border_l_1().border_color(palette.line)));
    }
    row
}

/// A fold's chevron, which says that a head opens its rows: Lucide's
/// chevron-right folded and chevron-down open, drawn with two strokes
/// at the row mark's size, in the head's own colour. A character would
/// draw on one desktop and stand in for a missing glyph on the next.
pub(crate) fn fold_chevron(open: bool, color: Rgba) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let scale = f32::from(bounds.size.width) / 16.;
            let at = |x: f32, y: f32| {
                gpui::point(
                    bounds.origin.x + px(x * scale),
                    bounds.origin.y + px(y * scale),
                )
            };
            let mut path = gpui::PathBuilder::stroke(px(1.8 * scale));
            match open {
                true => {
                    path.move_to(at(3.5, 6.));
                    path.line_to(at(8., 10.5));
                    path.line_to(at(12.5, 6.));
                }
                false => {
                    path.move_to(at(6., 3.5));
                    path.line_to(at(10.5, 8.));
                    path.line_to(at(6., 12.5));
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(super::metrics::ROW_MARK))
    .flex_none()
}

/// A dropdown's chevron, which says that a field opens a list: drawn with two
/// strokes, in the field's own colour. A character would draw on one desktop
/// and stand in for a missing glyph on the next.
pub(crate) fn chevron(color: Rgba) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let scale = f32::from(bounds.size.width) / 16.;
            let at = |x: f32, y: f32| {
                gpui::point(
                    bounds.origin.x + px(x * scale),
                    bounds.origin.y + px(y * scale),
                )
            };
            let mut path = gpui::PathBuilder::stroke(px(1.8 * scale));
            path.move_to(at(3.5, 6.));
            path.line_to(at(8., 10.5));
            path.line_to(at(12.5, 6.));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(rems(1.))
    .flex_none()
}

/// `text` cut after its first `budget` chars and ended with an ellipsis where
/// it is longer than that, else as it is. It is for the text of a flex item
/// that shrinks, where `truncate()` alone draws no ellipsis but clips the
/// glyph at the edge: in gpui 0.2.2 a line that does not wrap has no wrap
/// width (`src/elements/text.rs`, :347-353), is cut to a width only where the
/// layout gives a definite one (:356-371), and is measured once, at the width
/// its whole text wants, which every measure after returns (:373-378), so the
/// width the item shrinks to never reaches the cut and the line is drawn
/// whole under the item's `overflow_hidden`. The cut is made in the string
/// instead, which is plain and tested, and which the order gpui measures in
/// does not touch. The element keeps its `truncate()` as a second net, for a
/// row narrower than its budget was sized for (`metrics.rs` has them). A char
/// is a Unicode scalar value, so the cut is never inside a multi-byte one,
/// though it can part a letter from the accent after it. At the gpui bump,
/// try `truncate()` alone in a shrunk flex item: where it draws its ellipsis,
/// this and the budgets go.
pub(crate) fn shorten(text: &str, budget: usize) -> String {
    match text.char_indices().nth(budget) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_string(),
    }
}

/// The window's field: what is typed in, on the side ground with the
/// hairline border at three by two of padding, as the design system records
/// the window's form. A press in it focuses the line it holds. The caller
/// names it and gives it its keys.
pub(crate) fn field(focus: gpui::FocusHandle, input: Entity<Line>, palette: Palette) -> Div {
    div()
        .px_3()
        .py_2()
        .rounded_md()
        .border_1()
        .border_color(palette.line)
        .bg(palette.side)
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            window.focus(&focus, cx);
            window.prevent_default();
        })
        .child(input)
}

/// Where each Select's field stood when the window last drew it, by its
/// id, in the window's pixels: the list a Select opens floats over the page
/// ([`select_over`]) and is placed from these, one frame late, as the Decide
/// pane's pinned foot is. A list that opens over a field not yet drawn waits
/// that one frame. Cloned, it is the same record.
#[derive(Clone, Copy, PartialEq)]
struct SelectSpot {
    bounds: Bounds<Pixels>,
    window_width: Pixels,
}

#[derive(Clone, Default)]
pub(crate) struct SelectSpots(Rc<RefCell<HashMap<SharedString, SelectSpot>>>);

impl SelectSpots {
    /// Where the field `id` stood when last drawn.
    fn at(&self, id: &str) -> Option<SelectSpot> {
        self.0.borrow().get(id).copied()
    }

    /// Keeps where the field `id` stands now, and says whether that moved.
    fn keep(&self, id: SharedString, spot: SelectSpot) -> bool {
        self.0.borrow_mut().insert(id, spot) != Some(spot)
    }
}

/// A Select's field, as the design system has it: 32 px high, the choice and
/// a chevron that says it opens a list, brighter under the pointer. The
/// caller adds the press that opens the list, and says whether it stands
/// `open`. A choice longer than [`SELECT_CHOICE`] chars ends in an ellipsis.
/// `id` is its element id and, in a test, how it is found. Where it stands
/// is kept in `spots` at each frame, for its list to float from; a field
/// that moves while its list is open draws once more, so that the list
/// follows it.
pub(crate) fn select_field(
    id: impl Into<SharedString>,
    choice: String,
    open: bool,
    spots: &SelectSpots,
    palette: Palette,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    let (spots, kept) = (spots.clone(), id.clone());
    div()
        .id(id.clone())
        .debug_selector(move || id.to_string())
        .relative()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .min_h(px(32.))
        .px_3()
        .rounded_md()
        .border_1()
        .border_color(palette.line)
        .bg(palette.side)
        .cursor_pointer()
        .hover(|style| style.bg(palette.hover))
        .child(
            gpui::canvas(
                move |bounds, window, _| {
                    let spot = SelectSpot {
                        bounds,
                        window_width: window.viewport_size().width,
                    };
                    if spots.keep(kept.clone(), spot) && open {
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| (),
            )
            // Over the field's edge too, which an absolute child stands
            // inside of: the list takes the field's outer width.
            .absolute()
            .top(px(-1.))
            .right(px(-1.))
            .bottom(px(-1.))
            .left(px(-1.)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(shorten(&choice, SELECT_CHOICE)),
        )
        .child(chevron(palette.faint))
}

/// The list a Select opens: its rows ([`select_option`]), which the caller
/// adds, scrolling past its height. It floats under its field, over the
/// page, by [`select_float`] or [`select_over`], so that opening it moves
/// nothing.
pub(crate) fn select_list(
    id: impl Into<SharedString>,
    palette: Palette,
    scroll: &ScrollHandle,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    div()
        .id(id.clone())
        .debug_selector(move || id.to_string())
        .flex()
        .flex_col()
        .max_h(rems(14.))
        .overflow_y_scroll()
        .track_scroll(scroll)
        .rounded_md()
        .border_1()
        .border_color(palette.line)
        .bg(palette.side)
        .p_1()
}

/// A Select's `list` floating under its field `field` (as `spots` last saw
/// it), over everything drawn before it, at least the field's width and held
/// inside the window: a list near the window's foot is lifted over its
/// field until it is whole. A press outside it calls `shut`, but for a press
/// on its field, whose own press shuts it. None until the field has been
/// drawn once. This is for a list inside a panel that floats already
/// (deferred, as `agents.rs`'s `hang` is), which gpui cannot defer once
/// more: the caller makes it the panel's last child, so that it stands
/// over the rest. Anywhere else it is [`select_float`].
pub(crate) fn select_over(
    field: &str,
    list: Stateful<Div>,
    spots: &SelectSpots,
    palette: Palette,
    shut: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> Option<AnyElement> {
    let spot = spots.at(field)?;
    let under = spot.bounds;
    let max_width = (spot.window_width - px(16.)).max(under.size.width);
    Some(
        anchored()
            .position(point(under.left(), under.bottom() + px(4.)))
            .snap_to_window_with_margin(px(8.))
            .child(
                list.occlude()
                    .min_w(under.size.width)
                    .max_w(max_width)
                    .shadow(vec![gpui::BoxShadow {
                        color: palette.shadow.into(),
                        offset: point(px(0.), px(10.)),
                        blur_radius: px(30.),
                        spread_radius: px(0.),
                        inset: false,
                    }])
                    .on_mouse_down_out(move |event, window, cx| {
                        if !under.contains(&window.mouse_position()) {
                            shut(event, window, cx);
                        }
                    }),
            )
            .into_any_element(),
    )
}

/// A Select's `list` floating under its field over the page, as
/// [`select_over`] has it, drawn after the page, so that nothing on it
/// moves for the list and nothing stands over it.
pub(crate) fn select_float(
    field: &str,
    list: Stateful<Div>,
    spots: &SelectSpots,
    palette: Palette,
    shut: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> Option<AnyElement> {
    select_over(field, list, spots, palette, shut)
        .map(|list| deferred(list).with_priority(1).into_any_element())
}

/// One row of a Select's list, `here` where it is the choice, and on the
/// hover ground where the keys have `walked` to it. `at` is its element id
/// and, in a test, how it is found; the caller adds what it says and the
/// click that picks it.
pub(crate) fn select_option(
    at: String,
    here: bool,
    walked: bool,
    palette: Palette,
) -> Stateful<Div> {
    div()
        .id(SharedString::from(at.clone()))
        .debug_selector(move || at.clone())
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .px_2()
        .py_1()
        .rounded_md()
        .cursor_pointer()
        .when(here, |el| {
            el.bg(palette.open).font_weight(FontWeight::SEMIBOLD)
        })
        .when(walked, |el| el.bg(palette.hover))
        .when(!here, |el| el.hover(|style| style.bg(palette.hover)))
}

/// A drawn check mark, so the checkbox does not depend on a text glyph.
pub(crate) fn checkmark(color: Rgba) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let scale = f32::from(bounds.size.width) / 16.;
            let at = |x: f32, y: f32| {
                gpui::point(
                    bounds.origin.x + px(x * scale),
                    bounds.origin.y + px(y * scale),
                )
            };
            let mut path = gpui::PathBuilder::stroke(px(1.8 * scale));
            path.move_to(at(3.2, 8.2));
            path.line_to(at(6.5, 11.2));
            path.line_to(at(12.8, 4.8));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(rems(1.))
    .flex_none()
}

/// A checkbox: a box with a tick where `checked`, beside its label. The
/// caller puts the click on.
pub(crate) fn checkbox(label: String, checked: bool, palette: Palette) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .min_h(px(32.))
        .cursor_pointer()
        .child(
            div()
                .size(rems(1.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_sm()
                .border_1()
                .border_color(palette.line)
                .when(checked, |el| {
                    el.bg(palette.accent)
                        .border_color(palette.accent)
                        .child(checkmark(palette.on_accent))
                }),
        )
        .child(div().text_sm().child(label))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where the text is within its budget it is left as it is, and a cut
    /// that is one char past it replaces that char by the ellipsis. The
    /// budget counts chars, not bytes: `日本語` is nine bytes and three
    /// chars, and a cut among chars of two, three and four bytes falls
    /// between two of them.
    #[test]
    fn a_string_is_cut_after_its_budget_of_chars_and_no_sooner() {
        for (text, budget, shown) in [
            ("", 0, ""),
            ("", 3, ""),
            ("abc", 3, "abc"),
            ("abc", 4, "abc"),
            ("abcd", 3, "abc…"),
            ("abcd", 0, "…"),
            (
                "coreaudio:AppleUSBAudioEngine:Apple Inc.:Studio Display:4D7",
                18,
                "coreaudio:AppleUSB…",
            ),
            ("日本語", 3, "日本語"),
            ("日本語のマイク", 3, "日本語…"),
            ("éé", 2, "éé"),
            ("ééé", 2, "éé…"),
            ("🎤🎧", 2, "🎤🎧"),
            ("🎤🎧🎙🔊", 2, "🎤🎧…"),
            ("a日🎤z", 2, "a日…"),
            ("a日🎤z", 3, "a日🎤…"),
        ] {
            assert_eq!(shorten(text, budget), shown, "{text:?} in {budget}");
        }

        // At every budget, from none to past the string's end, the result
        // is its first chars and the ellipsis or the string whole: chars of
        // every width never have a cut through one.
        let text = "aé日🎤z日é🎤a";
        let chars: Vec<char> = text.chars().collect();
        for budget in 0..=chars.len() + 2 {
            let expected = match budget < chars.len() {
                true => format!("{}…", chars[..budget].iter().collect::<String>()),
                false => text.to_string(),
            };
            assert_eq!(shorten(text, budget), expected, "budget {budget}");
        }
    }
}
