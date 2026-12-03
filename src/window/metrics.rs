//! The window's measures: its fixed sizes, and the small functions that
//! fit a pane or a drawer beside them. In pixels where the frame stands
//! fixed, in rems where the words in it set the size.

use gpui::{Div, Pixels, div, prelude::*, px, rems};

use super::providers;
use crate::titlebar;

/// How high an image of a mail stands in the conversation, whatever its own
/// size: the room is there before the image is, so nothing moves under the
/// reader when it comes.
pub(crate) const IMAGE_HEIGHT: f32 = 240.;

/// The margin an image open over the window leaves out, each side, in
/// rems: what its fit is short of the window by.
pub(crate) const IMAGE_MARGIN: f32 = 2.;

/// The side of an attachment of the draft, above the line, in rems: its
/// name stands in it where it is no image, so it goes with the text size.
pub(crate) const ATTACHMENT: f32 = 3.5;

/// How wide the column of a pack ask's plan rows that holds the kind chip
/// stands, in rems: the longest of the usual kinds (`pointer`) whole, so
/// every row's name starts at one place. A longer kind (`subscription`)
/// pushes its own row's name past it. In rems because the word in it is.
pub(crate) const PLAN_KIND: f32 = 4.5;

/// How wide the Voice section's labels stand before their fields, in rems:
/// the longest of them (`microphone`) whole, and every field after it at one
/// place. In rems because the words in it are.
pub(crate) const VOICE_LABEL: f32 = 6.;

/// How many chars of a microphone's id its row in the Voice settings' list
/// shows before an ellipsis (`ui::shorten`). Measured as DejaVu Sans draws
/// it (the widest sans of the desktops here, and the font the Linux shots
/// draw in) at the base text size, 14 pixels, with the picker at its widest,
/// 28 rems: the list's border and padding and the row's leave 414 pixels
/// for the row's two texts and the gap between them. The tightest row of
/// the shots' microphones is the Studio Display's, the one chosen and so
/// drawn bold: its name takes 211 of them, which leaves 203 for the id.
/// 18 chars and the ellipsis take 175 of those; 22 would take 211 and cut
/// the ellipsis itself. The Mac's own font is narrower still. Everything in
/// the row is in rems but its hairlines, so this holds at every text size
/// where the picker stands at its widest; below that, the row's
/// `truncate()` cuts where the room ends, as it did.
pub(crate) const INPUT_NOTE: usize = 18;

/// How many chars of a microphone's name its row in the Voice settings' list
/// shows before an ellipsis (`ui::shorten`), measured as [`INPUT_NOTE`] is,
/// in the same 414 pixels of the picker at its widest. The longest name of
/// the shots' microphones, the Studio Display's, is 25 chars and stands
/// whole: drawn bold in the chosen row it takes 211 pixels, which leaves the
/// 203 that [`INPUT_NOTE`] counts on for the id. A longer name is cut there,
/// and its 25 chars and the ellipsis take 226, which leave 188 for the id's
/// 175. Left to the name's own cap, 16 rems or 256 pixels, a long name would
/// leave the id 158, and the id's `truncate()` would clip it mid-glyph, as it
/// did the name. The Mac's own font is narrower still. A name of wider
/// letters than the Studio Display's is cut by its `truncate()` where its
/// room ends, as it was.
pub(crate) const INPUT_NAME: usize = 25;

/// How many chars of a voice's note its row in the Voice settings' list
/// shows before an ellipsis (`ui::shorten`), measured as
/// [`INPUT_NOTE`] is, with the picker at its widest, 22 rems: 318 pixels
/// for the name and the note. Beside the widest name, `meridian`, drawn
/// bold where it is the choice, 248 are left for the note, and 26 chars and
/// the ellipsis take 225 of those. The longest note OpenAI's guide gives,
/// `English, North American`, is 23 chars and stands whole, in the widest
/// row 262 of the 318 pixels, so no note is cut today; a longer one the
/// guide adds is cut where it would not fit, and a test holds the notes
/// to this number.
pub(crate) const VOICE_NOTE: usize = 26;

/// How many chars of its choice a Select's field shows before an ellipsis
/// (`ui::shorten`), measured as [`INPUT_NOTE`] is, in the narrower of the
/// two fields, the voice's, at its widest, 22 rems: its border, padding, gap
/// and chevron leave 302 pixels for the choice, and 32 chars of a long id and
/// the ellipsis take 267 of those. The microphone's field, at 28 rems, has
/// 398 pixels and room over. The choice is a long id before the list is
/// read; where the microphone that was chosen is not plugged in it is
/// [`INPUT_KEPT`] chars of the id and the words that say so.
pub(crate) const SELECT_CHOICE: usize = 32;

/// How many chars of the id of a microphone that is not plugged in its field
/// in the Voice settings keeps before an ellipsis (`ui::shorten`), the words
/// ` (not found)` standing after it. Arithmetic, not measured: the field
/// shows [`SELECT_CHOICE`] chars whole and cuts a longer choice at its end,
/// where these words would be, so the id keeps that less the ellipsis (1),
/// the words (12) and one to spare. An id of as many chars or fewer stands
/// whole.
pub(crate) const INPUT_KEPT: usize = SELECT_CHOICE - 14;

/// A question line's minimum width in pixels: enough for the asker's
/// source label at the root text size; its words move below the label if
/// both do not fit.
pub(crate) const ASK_QUESTION_MIN: f32 = 200.;

/// The list's width in pixels at the usual text size: direction 1's
/// 352, which at the window's usual 960 wide leaves the pane 544
/// (960 − 64 rail − 352), wide enough that no lever label and no list
/// title in the shot's content is cut. Drawn through rems as the other
/// text-bearing widths are, and capped in [`Footplate::column`] so the
/// pane keeps its 290: at the floor the list narrows to 270 for that,
/// and stands at its full 352 from 706 wide up. [`drawer_fits`] counts
/// with the same rule.
pub(crate) const LIST: f32 = 352.;

/// The list's cap, in pixels, which keeps the reading pane at 290 pixels
/// at the usual text size and grows with the text.
pub(crate) fn list_cap(window: Pixels, rem: f32) -> f32 {
    (f32::from(window) - RAIL - 290. * rem / 16.).max(160.)
}

/// The Agents view's list column in pixels at the usual text size: the
/// design's (yardr-design-8c80, direction 2) 220, which holds its three
/// entries and the stages under Routing and leaves the pane the room its
/// bands' one line wants. Decide's column has it too, as its held frame
/// draws it, for the room its long cards and key hint bar want; every other
/// list is [`LIST`]. Capped as the list is ([`list_cap`]).
pub(crate) const AGENTS_LIST: f32 = 220.;

/// The reading pane's width after the list takes its capped width.
pub(crate) fn pane_width(window: Pixels, rem: f32) -> f32 {
    pane_width_at(LIST, window, rem)
}

/// The pane's width beside a list column `list` pixels wide at the usual
/// text size ([`LIST`], or [`AGENTS_LIST`] for the Agents view), capped as
/// the list is.
pub(crate) fn pane_width_at(list: f32, window: Pixels, rem: f32) -> f32 {
    let list = (list * rem / 16.).min(list_cap(window, rem));
    f32::from(window) - RAIL - list
}

/// The least pane the Providers entry's bands stand on one line in, in
/// rems: the pane's sides (24 pixels each), the band's (16 and 12 and its
/// border), the two gaps between its parts (18 each), the name block, one
/// window (its label, bar and percent) and the right end. A narrower pane
/// lets the name block take what the line leaves, and each band wraps, as
/// the window's floor leaves it; at 1200 the pane is 916, and holds them.
pub(crate) const LEDGER_LEAST: f32 = 3.
    + 1.875
    + 2.25
    + providers::WHO_WIDTH
    + 5.
    + providers::WINDOW_BAR_WIDTH
    + 3.
    + providers::END_LEAST;

/// Whether a pane `pane` pixels wide, at a rem of `rem` pixels, holds the
/// providers' bands on one line ([`LEDGER_LEAST`]).
pub(crate) fn ledger_fits(pane: f32, rem: f32) -> bool {
    pane >= LEDGER_LEAST * rem
}

/// A list row's lamp, in pixels: the dot before a row's title that says
/// whose turn it is, as the crew's rows have it, and the gap after it,
/// which the lines under the title are indented by so they stand under
/// its first letter.
pub(crate) const ROW_LAMP: f32 = 8.;
pub(crate) const ROW_LAMP_GAP: f32 = 8.;

/// A dealt with row's outcome mark in pixels: Lucide's glyph, at a size
/// that sits in the lamp's room with a gap before the title.
pub(crate) const ROW_MARK: f32 = 12.;

/// The char budgets of a dealt with row's lines in Decide's column, which
/// end in an ellipsis past them (`ui::shorten`): gpui's `truncate()` clips
/// mid-glyph in a row's flex items. In the column's 220 ([`AGENTS_LIST`]) a
/// title of 26 chars at the label size fits, and under it the outcome and
/// its detail of 18 at the meta size beside the bead's short id.
pub(crate) const ROW_TITLE_CHARS: usize = 26;
pub(crate) const ROW_DETAIL_CHARS: usize = 18;

/// The budgets of a dealt with row's second line, outcome then detail, from
/// [`ROW_DETAIL_CHARS`]: the outcome keeps up to two thirds of it, and the
/// detail what is left after it and its `· `, never less than four.
pub(crate) fn row_detail_budgets(outcome: &str) -> (usize, usize) {
    let outcome = outcome.chars().count().min(ROW_DETAIL_CHARS * 2 / 3);
    (outcome, ROW_DETAIL_CHARS.saturating_sub(outcome + 2).max(4))
}

/// A lever's measures, in pixels where the frame stands fixed and rems
/// where its words do: the key plate's least height is the control's
/// (32, the tokens' `--control-h`), its radius the control's (6), the
/// card's the card's (8). A lever row is one option of an ask card: its
/// plate, its label and its consequence, outlined where it stands
/// chosen or recommended, never filled (the one-fill rule: a card's
/// only fill is its Answer or Approve button). A card's moves are one
/// row of buttons with key chips, at the control's height and radius.
pub(crate) const LEVER_H: f32 = 32.;
pub(crate) const RADIUS_CONTROL: f32 = 6.;
pub(crate) const RADIUS_CARD: f32 = 8.;

/// The rail's width in pixels, fixed: room for a label under each
/// icon, as the review has it.
pub(crate) const RAIL: f32 = 64.;

/// The window's narrowest width in pixels, which main.rs sets as its
/// minimum: the 560 the list (capped at 48 hundredths of the window
/// there) and the pane beside it have between them, and the rail beside
/// those, so that no pane gives up room for the rail. The tests of the
/// narrowest window read this number too.
pub(crate) const WINDOW_MIN: f32 = 560. + RAIL;

/// The window's shortest height in pixels, which main.rs sets as its
/// minimum beside [`WINDOW_MIN`]: the 360 the rail's foot held Feedback and
/// the gear in under a Mac's title bar, and what the Agents tile takes
/// above them ([`RAIL_WORD_TILE`]). The tests of the narrowest window read
/// this number too.
pub(crate) const WINDOW_MIN_H: f32 = 360. + RAIL_WORD_TILE;

/// A rail tile's width in pixels: the glyph with its label under it, in
/// the rail with its padding on both sides, 6 + 52 + 6.
pub(crate) const RAIL_TILE: f32 = 52.;

/// What a rail tile of a word alone takes of the foot's height in pixels,
/// as Feedback's and Agents' are: its label's line (the 10 pixels of
/// [`RAIL_LABEL`] at gpui's line height of 1.618, 16.2), 4 of padding
/// above and below it, and the 4 of margin that parts it from the tile
/// above, rounded up. The foot of the rail holds one such tile more than
/// it did, and the window's least height is raised by this much.
pub(crate) const RAIL_WORD_TILE: f32 = 29.;

/// A rail label's size in pixels, fixed with its tile.
pub(crate) const RAIL_LABEL: f32 = 10.;

/// The dot a rail tile of a word alone carries where something needs the
/// person, in pixels: small enough to stand in the tile's corner clear of
/// the word's last letter, which the mode badges' 16 would cover.
pub(crate) const RAIL_DOT: f32 = 6.;

/// How far in from the list's left edge a head's first item stands where
/// the content reaches up into the title bar, in pixels: the list starts
/// at the rail's edge, and the traffic lights run 5 pixels past it, so the
/// item begins where [`titlebar::CLEAR`] says, from the window's left. In
/// pixels as the lights are, whatever the text.
pub(crate) const HEAD_INSET: f32 = titlebar::CLEAR - RAIL;

/// A track's station at its narrowest, in pixels at the usual text
/// size, drawn through [`grown`]: the board's 82, room for the node
/// with the track through it and one bead chip. Stations share the
/// card's width past that, and the track scrolls sideways past the
/// pane's edge.
pub(crate) const TRACK_STATION: f32 = 82.;

/// A quiet flow's name in its one line, in pixels at the usual text
/// size, drawn through [`grown`]: the board's 150, past which the name
/// ends in an ellipsis and the path takes the rest of the row.
pub(crate) const QUIET_NAME: f32 = 150.;

/// How many chars of a quiet flow's name its one line shows before an
/// ellipsis (`ui::shorten`): 20 at the meta size take 140 of the
/// [`QUIET_NAME`] pixels as DejaVu Sans draws them, with the ellipsis
/// past them. The row's `truncate()` cuts what is left where the pane
/// is narrower.
pub(crate) const QUIET_NAME_CHARS: usize = 20;

/// A flow list row's short id in pixels at the usual text size, drawn
/// through [`grown`]: the board's 44, a four-letter headcode in mono
/// with room past it, so the titles start at one place.
pub(crate) const FLOW_ID: f32 = 44.;

/// The chars before an ellipsis in a flow-list row's title and metadata,
/// sized to the pane the row stands in. The fixed width is its padding,
/// mark, id and gaps; the text widths use conservative character advances
/// for the body and meta roles at the widest desktop sans.
pub(crate) fn flow_row_budgets(
    pane: f32,
    rem: f32,
    title_len: usize,
    meta_len: usize,
) -> (usize, usize) {
    let scale = rem / 16.;
    let fixed = 40. + (FLOW_ID + 36.) * scale;
    let available = (pane - fixed).max(0.);
    let title_advance = 8.5 * scale;
    let meta_advance = 7. * scale;
    let title_reserve = (title_len.min(13) + 1) as f32 * title_advance;
    let meta_visible = ((available - title_reserve).max(0.) / meta_advance).floor() as usize;
    let meta_budget = before_ellipsis(meta_len, meta_visible);
    let shown_meta = shown_chars(meta_len, meta_visible);
    let title_visible =
        ((available - shown_meta as f32 * meta_advance).max(0.) / title_advance).floor() as usize;
    (before_ellipsis(title_len, title_visible), meta_budget)
}

/// The chars before an ellipsis in a flow group head's stage and group
/// words. It leaves at least 18 meta chars for the group words, then gives
/// the remaining width to the stage name. The head's padding, its 10 wide
/// mark and its fold's chevron at the right end (`ROW_MARK`) stand outside
/// them, with the three gaps between the four.
pub(crate) fn flow_group_budgets(
    pane: f32,
    rem: f32,
    stage_len: usize,
    words_len: usize,
) -> (usize, usize) {
    let scale = rem / 16.;
    let fixed = 42. + 30. * scale + ROW_MARK;
    let title_advance = 8.5 * scale;
    let meta_advance = 7. * scale;
    let stage_visible =
        ((pane - fixed - 18. * meta_advance).max(0.) / title_advance).floor() as usize;
    let shown_stage = shown_chars(stage_len, stage_visible);
    let words_visible = ((pane - fixed - shown_stage as f32 * title_advance).max(0.) / meta_advance)
        .floor() as usize;
    (
        before_ellipsis(stage_len, stage_visible),
        before_ellipsis(words_len, words_visible),
    )
}

/// The chars before an ellipsis in the folded list of empty stages: its
/// count keeps its place, and the remaining width holds their names.
pub(crate) fn flow_empty_budgets(
    pane: f32,
    rem: f32,
    count_len: usize,
    names_len: usize,
) -> (usize, usize) {
    let scale = rem / 16.;
    let fixed = 32. + 36. * scale;
    let title_advance = 8.5 * scale;
    let meta_advance = 7. * scale;
    let count_visible = ((pane - fixed).max(0.) / title_advance).floor() as usize;
    let shown_count = shown_chars(count_len, count_visible);
    let names_visible = ((pane - fixed - shown_count as f32 * title_advance).max(0.) / meta_advance)
        .floor() as usize;
    (
        before_ellipsis(count_len, count_visible),
        before_ellipsis(names_len, names_visible),
    )
}

/// The chars before an ellipsis in one unfolded empty-stage row. The
/// stage has the room past its mark, gaps, padding and "empty" label.
pub(crate) fn flow_empty_stage_budget(pane: f32, rem: f32, stage_len: usize) -> usize {
    let scale = rem / 16.;
    let fixed = 42. + 20. * scale + 5. * 7. * scale;
    let visible = ((pane - fixed).max(0.) / (8.5 * scale)).floor() as usize;
    before_ellipsis(stage_len, visible)
}

/// The chars before an ellipsis in a quiet flow's path on the panel: the
/// room past the panel's padding, the row's padding, the name's box, the
/// row's two gaps and the backlog's words, which stand whole. The path's
/// room moves with the pane, so the budget is figured from its width, as
/// the flow list's are; the row's `truncate()` cuts what is left where the
/// pane is narrower still.
pub(crate) fn flow_quiet_path_budget(
    pane: f32,
    rem: f32,
    path_len: usize,
    backlog_len: usize,
) -> usize {
    let scale = rem / 16.;
    let name = QUIET_NAME.max(QUIET_NAME / 16. * rem);
    let fixed = 2. * rem + 1.5 * rem + name + 1.5 * rem;
    let meta_advance = 7. * scale;
    let visible = ((pane - fixed - backlog_len as f32 * meta_advance).max(0.) / meta_advance)
        .floor() as usize;
    before_ellipsis(path_len, visible)
}

/// The chars before an ellipsis in a directory flow's path on its Line
/// window button: the room past the body's padding (a rem either side)
/// and the button's padding (half a rem either side) and border, less
/// the label's other words, which stand whole. The button takes its own
/// wrapped row at most, so the budget is figured from the pane's width,
/// as the flow list's are; widen the window and the cut path stands
/// whole again.
pub(crate) fn line_flow_dir_budget(pane: f32, rem: f32, words_len: usize, dir_len: usize) -> usize {
    let scale = rem / 16.;
    let fixed = 3. * rem + 2.;
    let advance = 8.5 * scale;
    let visible = ((pane - fixed).max(0.) / advance).floor() as usize;
    before_ellipsis(
        dir_len,
        visible.saturating_sub(words_len.saturating_sub(dir_len)),
    )
}

/// A Line window chip's height in pixels at the least: the Context button's
/// 28, a control for a text that stands in a column of words.
pub(crate) const LINE_CHIP_H: f32 = 28.;

/// How many chars of a chip's kind (`Prompt · <group>`) stand before an
/// ellipsis (`ui::shorten`): the group's name is the part that can be long,
/// and the kind keeps its place whole so that the first line gives way.
pub(crate) const LINE_CHIP_KIND_CHARS: usize = 32;

/// The fewest chars of a chip's first line worth showing where it has to be
/// cut: with less room than this the chip says its kind and its lines counted
/// alone, since a sliver of a line tells nothing.
pub(crate) const LINE_CHIP_FIRST_LEAST: usize = 6;

/// The chars before an ellipsis in a Line window chip's first line: the room
/// past the body's padding (a rem either side), the chip's border and its
/// padding (half a rem either side), the three gaps between its four parts,
/// its fold's chevron at the right end (`ROW_MARK`) and the kind and the line
/// count, which stand whole. The room moves with the pane, so the budget is
/// figured from its width, as the flow list's are; the line's `truncate()`
/// cuts what is left where the pane is narrower still. `None` where the line
/// would be cut to less than [`LINE_CHIP_FIRST_LEAST`]: the chip leaves it out.
pub(crate) fn line_chip_budget(
    pane: f32,
    rem: f32,
    kind_len: usize,
    count_len: usize,
    first_len: usize,
) -> Option<usize> {
    let scale = rem / 16.;
    let fixed = 2. * rem + 2. + rem + 1.5 * rem + ROW_MARK;
    let advance = 7. * scale;
    let visible = ((pane - fixed - (kind_len + count_len) as f32 * advance).max(0.) / advance)
        .floor() as usize;
    if first_len > visible && visible < LINE_CHIP_FIRST_LEAST {
        return None;
    }
    Some(before_ellipsis(first_len, visible))
}

/// The fewest readable chars a track head's flow name keeps: where the
/// budget with the chip falls below this and the name is cut, the chip
/// yields and the name is budgeted without it, since the name identifies
/// where the chip classifies. Four names the flow where an ellipsis
/// alone would not.
pub(crate) const PANEL_HEAD_NAME_FLOOR: usize = 4;

/// The chars before an ellipsis in a track head's flow name: the room past
/// the panel's and the card's padding, the row's gaps, the chip and the
/// meta, which stand whole — the head holds one line, and the name is what
/// clips. `chip_len` is 0 where the head draws no chip, and counts no box
/// then. The row's `truncate()` cuts what is left where the pane is
/// narrower still.
pub(crate) fn panel_head_name_budget(
    pane: f32,
    rem: f32,
    name_len: usize,
    chip_len: usize,
    status_len: usize,
    backlog_len: usize,
) -> usize {
    let scale = rem / 16.;
    // The panel's padding either side, the card's padding and border, and
    // the row's gaps: three where the chip stands, two where it does not.
    let gaps = match chip_len {
        0 => 2.,
        _ => 3.,
    } * 0.5
        * rem;
    let fixed = 2. * rem + 1.5 * rem + 2. + gaps;
    // The chip's border and padding with its words, which stand in mono
    // where the window has one: Menlo and DejaVu Sans Mono advance a hair
    // past 7 pixels a char at the code size, and 7.5 covers them.
    let chip = match chip_len {
        0 => 0.,
        _ => 2. + 0.5 * rem + chip_len as f32 * 7.5 * scale,
    };
    let meta = (status_len + backlog_len) as f32 * 7. * scale;
    let visible = ((pane - fixed - chip - meta).max(0.) / (8.5 * scale)).floor() as usize;
    before_ellipsis(name_len, visible)
}

/// Whether the flow strip's stations run past the pane's edge: their knots
/// and ties with their labels' chars, against the strip's inner width. The
/// labels' advance runs under typical text, with a margin past the edge, so
/// the overflow mark stands only where the track plainly runs on: a strip
/// past the edge by a few pixels shows no mark, and a fitting one never
/// grows one.
pub(crate) fn flow_strip_overflows(pane: f32, rem: f32, labels: &[usize]) -> bool {
    if labels.is_empty() {
        return false;
    }
    let scale = rem / 16.;
    let stations: f32 = labels
        .iter()
        .map(|chars| 10. + 0.375 * rem + *chars as f32 * 6. * scale)
        .sum();
    let ties = (labels.len() - 1) as f32 * (20. + 0.75 * rem);
    stations + ties > pane - 2. * rem + 16. * scale
}

/// One Line window track cell's width in pixels, fixed: the stage's
/// name, who serves it and its open count, whatever the text.
pub(crate) const LINE_TRACK_CELL: f32 = 132.;

/// Whether the Line window's stage track runs past the pane's edge: its
/// cells' fixed widths against the body's inner width. The margin past
/// the edge is the panel strip's, so the overflow mark stands only where
/// the track plainly runs on, never for a few pixels.
pub(crate) fn line_track_overflows(pane: f32, rem: f32, stages: usize) -> bool {
    if stages == 0 {
        return false;
    }
    let scale = rem / 16.;
    stages as f32 * LINE_TRACK_CELL > pane - 2. * rem + 16. * scale
}

/// Build's measures are the kit's drawing of the line (`Build.jsx` and
/// `window.css` of yardr-design), in pixels: a stage's disc, a fold stop,
/// the step between two of them and the strokes are drawn at the size they
/// are drawn, and the words under them are cut to the step instead.
///
/// A stage's disc: 44 across.
pub(crate) const BUILD_DISC: f32 = 44.;

/// A fold stop's width: 56 across and as high as a disc.
pub(crate) const BUILD_FOLD: f32 = 56.;

/// The "+" between two stops and after the last: 28 across, with a halo of
/// the pane's own ground 6 round it, which cuts the track under it.
pub(crate) const BUILD_PLUS: f32 = 28.;
pub(crate) const BUILD_PLUS_HALO: f32 = 6.;

/// The widest step between two stops' centres, which a short line leaves
/// at: 148.4, the step of five stages at the drawing's pane.
pub(crate) const BUILD_STEP_MOST: f32 = 148.4;

/// The drawing's least step, which its twelve-stage line is set at: below
/// it the names under the discs would meet. A line that does not fit at it
/// folds.
pub(crate) const BUILD_STEP_LEAST: f32 = 96.;

/// The step at the floor, where the pane is the window's narrowest and the
/// line is one row of fixed steps that scrolls.
pub(crate) const BUILD_STEP_FLOOR: f32 = 100.;

/// What each level a curve under the track is stacked at takes in height:
/// its corner, the words under it and a gap.
pub(crate) const BUILD_LEVEL: f32 = 40.;

/// The yardmaster's column beside a flow in Build, in pixels at the usual
/// text size, drawn through [`grown`]: the drawing's 300, the list's place
/// while Build is open.
pub(crate) const BUILD_COLUMN: f32 = 300.;

/// A flow's pane in Build at its narrowest, in pixels at the usual text
/// size: what the window's minimum leaves it, 560, with neither the list
/// nor the column beside it. The drawing's floor is this pane.
pub(crate) const BUILD_PANE: f32 = WINDOW_MIN - RAIL;

/// How wide the yardmaster's column stands in Build, in pixels, at a rem of
/// `rem` pixels: [`grown`]'s width.
pub(crate) fn build_column(rem: f32) -> f32 {
    BUILD_COLUMN.max(BUILD_COLUMN / 16. * rem)
}

/// Whether the window `window` pixels wide holds the yardmaster's column
/// beside a flow in Build: the pane keeps more than its floor. Where it does
/// not the column is not drawn, and nothing takes the list's place, since
/// the line needs the width: at the window's 624 the pane has all 560, and
/// the rail's Crew opens the same conversation. `rem` is the window's rem in
/// pixels.
pub(crate) fn build_column_fits(window: Pixels, rem: f32) -> bool {
    f32::from(window) - RAIL - build_column(rem) > BUILD_PANE * rem / 16.
}

/// The width of a flow's pane in Build in a window `window` pixels wide:
/// what the rail leaves, less the column where one stands. The list is not
/// beside it while Build is open.
pub(crate) fn build_pane(window: Pixels, rem: f32, column: bool) -> f32 {
    let column = if column { build_column(rem) } else { 0. };
    f32::from(window) - RAIL - column
}

/// Whether the pane is at its floor, which the window's minimum width
/// leaves it at, 560 at the usual text size ([`BUILD_PANE`]): Build draws
/// one row at a fixed step and leaves the other flows out. The column
/// beside the pane is drawn only where it keeps the pane past this
/// ([`build_column_fits`]).
pub(crate) fn build_floor(pane: f32, rem: f32) -> bool {
    pane <= BUILD_PANE * rem / 16.
}

/// Where the first stop's centre stands from the pane's left, and how far
/// the track runs past the last: the drawing's 84 and 32, and at the floor
/// its 56 and a smaller one, since the floor's track scrolls.
fn build_margins(pane: f32, rem: f32) -> (f32, f32) {
    match build_floor(pane, rem) {
        true => (56., 16.),
        false => (84., 32.),
    }
}

/// How the track stands in a pane: where the first stop's centre is, the
/// step between centres, and how wide the whole is, which is the pane's
/// where the stops fit and wider where the track scrolls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BuildTrack {
    pub(crate) left: f32,
    pub(crate) step: f32,
    pub(crate) width: f32,
}

/// How far past the last stop's words a track that scrolls runs: a hairline
/// of room, where the margin the pane is asked for to fit them is more.
const BUILD_TAIL: f32 = 8.;

/// The track of `stops` stops in a pane of `pane` pixels: the step is the
/// pane less its margins over the stops less a half, since the line runs on
/// half a step past the last stop, held between the least step and the most
/// and fixed at the floor's. The track is as wide as the pane, or wider
/// where the last stop's words would be cut by it: a line that stands in the
/// pane with less than its margin to spare does not scroll.
pub(crate) fn build_track(pane: f32, rem: f32, stops: usize) -> BuildTrack {
    let (left, edge) = build_margins(pane, rem);
    let count = stops.max(1) as f32 - 0.5;
    let step = match build_floor(pane, rem) {
        true => BUILD_STEP_FLOOR,
        false => ((pane - left - edge) / count).clamp(BUILD_STEP_LEAST, BUILD_STEP_MOST),
    };
    BuildTrack {
        left,
        step,
        width: pane.max(left + count * step + BUILD_TAIL),
    }
}

/// How many stops the pane holds at the least step: a line with more
/// stages than this folds its runs, and a line with no more stands whole.
pub(crate) fn build_room(pane: f32, rem: f32) -> usize {
    let (left, edge) = build_margins(pane, rem);
    let least = match build_floor(pane, rem) {
        true => BUILD_STEP_FLOOR,
        false => BUILD_STEP_LEAST,
    };
    (((pane - left - edge) / least + 0.5).floor().max(1.)) as usize
}

/// How many chars of a stage's name stand under its disc before an
/// ellipsis (`ui::shorten`): the room under it, the step less a gap and at
/// most 140, over a char of the title role's semibold, 8.5 pixels at the
/// usual text size in DejaVu Sans, the widest sans of the desktops here.
pub(crate) fn build_name_budget(step: f32, rem: f32) -> usize {
    (build_label_room(step) / (8.5 * rem / 16.)) as usize
}

/// How many chars of who works a stage, or of a fold stop's names, stand
/// under it before an ellipsis, as [`build_name_budget`], over a char of
/// the body role, 7.2 pixels, which the code role's mono also is.
pub(crate) fn build_who_budget(step: f32, rem: f32) -> usize {
    (build_label_room(step) / (7.2 * rem / 16.)) as usize
}

/// What a stop's words may take across, in pixels.
fn build_label_room(step: f32) -> f32 {
    (step - 12.).min(140.)
}

/// The levels the curves under the track stand at, so that none runs over
/// another. `rooms` is each curve's room from left to right, its span or
/// its words, whichever is wider; the shortest is placed first, each at the
/// lowest level where it meets no curve already there. Level 0 is the
/// nearest the track.
pub(crate) fn build_levels(rooms: &[(f32, f32)]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..rooms.len()).collect();
    order.sort_by(|a, b| {
        let width = |at: &usize| rooms[*at].1 - rooms[*at].0;
        width(a).total_cmp(&width(b)).then(a.cmp(b))
    });
    let mut levels = vec![0; rooms.len()];
    let mut placed: Vec<(usize, (f32, f32))> = Vec::new();
    for at in order {
        let (left, right) = rooms[at];
        let mut level = 0;
        while placed
            .iter()
            .any(|(at, (a, b))| *at == level && left < *b && *a < right)
        {
            level += 1;
        }
        placed.push((level, (left, right)));
        levels[at] = level;
    }
    levels
}

/// The stage's panel and the sheet its stage file is edited in are the
/// kit's drawing too (`StageEditor.jsx` and `window.css`), in pixels. Both
/// stand in from the pane's sides by 40 where the pane has the room, and by
/// the pane's own 16 where it does not.
pub(crate) const BUILD_MARGIN: f32 = 40.;

/// The sheet's width at the most, and its height: the drawing's 756 by 584,
/// which a pane that is smaller than them gives up.
pub(crate) const BUILD_SHEET_WIDE: f32 = 756.;
pub(crate) const BUILD_SHEET_HIGH: f32 = 584.;

/// A type tile of the panel: 96 by 64, three in a row 8 apart, as narrow as
/// 64 where the pane is the floor's and has not the room for 96.
pub(crate) const BUILD_TILE_WIDE: f32 = 96.;
pub(crate) const BUILD_TILE_LEAST: f32 = 64.;
pub(crate) const BUILD_TILE_HIGH: f32 = 64.;

/// How many lines of a text the panel reads in place before it folds the
/// rest behind "Show the whole file". The drawer folds at 30.
pub(crate) const BUILD_FOLD_LINES: usize = 8;

/// The notch under which the panel points at its stage: 16 across at its
/// base and 8 high.
pub(crate) const BUILD_NOTCH_WIDE: f32 = 16.;
pub(crate) const BUILD_NOTCH_HIGH: f32 = 8.;

/// The least a text of the panel is across, what stands between two of
/// them, and how wide a person's members stand: two texts side by side, or
/// the members and a text, where the panel has the room for both, else one
/// under the other.
pub(crate) const BUILD_COLUMN_LEAST: f32 = 240.;
pub(crate) const BUILD_COLUMN_GAP: f32 = 24.;
pub(crate) const BUILD_MEMBERS_WIDE: f32 = 200.;

/// The panel's head: the stage's name 160 across, the three tiles in a row
/// of 304 and who works the stage, which has 120 at the least.
pub(crate) const BUILD_NAME_WIDE: f32 = 160.;
pub(crate) const BUILD_TILES_WIDE: f32 = 3. * BUILD_TILE_WIDE + 2. * 8.;
pub(crate) const BUILD_WHO_LEAST: f32 = 120.;

/// How far in from the pane's sides the panel and the sheet stand: 40 where
/// the pane is 600 wide or more, else the pane's 16.
pub(crate) fn build_margin(pane: f32) -> f32 {
    match pane >= 600. {
        true => BUILD_MARGIN,
        false => 16.,
    }
}

/// How wide the sheet is: the pane less its margins, at most the drawing's
/// 756.
pub(crate) fn build_sheet_wide(pane: f32) -> f32 {
    (pane - 2. * build_margin(pane)).clamp(0., BUILD_SHEET_WIDE)
}

/// How wide the panel's texts stand across: the pane less the panel's
/// margins, its edge and its padding, or less its padding alone for the page
/// of the floor.
pub(crate) fn build_panel_inner(pane: f32, page: bool) -> f32 {
    match page {
        true => pane - 32.,
        false => pane - 2. * build_margin(pane) - 34.,
    }
}

/// How the panel's two columns stand in `inner` across: side by side, as
/// wide as each is, where each has its least and the gap stands between
/// them, else none, and each stands under the other across the whole.
/// `first` is the first column's own width where it has one (a person's
/// members). Each width is given to the column and not left to a row's
/// flexing, which gpui does not hand on to the text laid out inside it: the
/// text wraps for a width of its own, wider than the column it stands in.
pub(crate) fn build_widths(inner: f32, first: Option<f32>) -> Option<(f32, f32)> {
    let least = first.unwrap_or(BUILD_COLUMN_LEAST);
    if inner < least + BUILD_COLUMN_GAP + BUILD_COLUMN_LEAST {
        return None;
    }
    let first = first.unwrap_or((inner - BUILD_COLUMN_GAP) / 2.);
    Some((first, inner - BUILD_COLUMN_GAP - first))
}

/// How the panel's head is set in `inner` across: the name, the tiles and
/// who works the stage in one row where the last has its least beside the
/// other two; the name and the tiles in a row and who works it under them
/// where they fit; and each under the last where they do not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum BuildHead {
    Row,
    Pair,
    Stack,
}

pub(crate) fn build_head(inner: f32) -> BuildHead {
    let pair = BUILD_NAME_WIDE + BUILD_COLUMN_GAP + BUILD_TILES_WIDE;
    match inner {
        inner if inner >= pair + BUILD_COLUMN_GAP + BUILD_WHO_LEAST => BuildHead::Row,
        inner if inner >= pair => BuildHead::Pair,
        _ => BuildHead::Stack,
    }
}

/// Where the panel's notch stands from the panel's left edge: under the
/// stage's disc, which stands `disc` from the pane's left on a track that is
/// scrolled `scrolled` (zero or less), and held clear of the panel's
/// corners so that the notch never sits on one.
pub(crate) fn build_notch(disc: f32, scrolled: f32, pane: f32) -> f32 {
    let margin = build_margin(pane);
    let clear = BUILD_NOTCH_WIDE / 2. + 12.;
    (disc + scrolled - margin).clamp(clear, (pane - 2. * margin - clear).max(clear))
}

fn before_ellipsis(length: usize, visible: usize) -> usize {
    if length > visible {
        visible.saturating_sub(1)
    } else {
        length
    }
}

fn shown_chars(length: usize, visible: usize) -> usize {
    if length > visible {
        visible.max(1)
    } else {
        length
    }
}

/// The switcher's list in rems, drawn once: its narrowest and its widest.
/// They are in rems because the hint line in it is: a list in pixels cut
/// its words at the larger text sizes. Sized for the footer's hint line
/// `↑↓ move · ↵ open · esc close · + add a yard · ? all keys`, as DejaVu
/// Sans draws it (the widest sans of the desktops here, and the font the
/// Linux shots draw in), plus the footer's padding and the list's border,
/// at the usual 16-pixel rem: the line, 340 pixels, between 12 of padding
/// each side with a 1-pixel border. The widest, 480, holds it on one line
/// at the usual size with every row's ctrl+N whole; the narrowest, 320,
/// leaves room to shrink, the hint line eliding, at a larger text size or
/// a narrow window. Where the window's width less the rail is narrower
/// still, the list is capped at that.
///
/// The test beside the switcher's rows holds the hint and every key
/// inside at the usual size and the largest.
pub(crate) const SWITCHER_MIN: f32 = 20.;
pub(crate) const SWITCHER_MAX: f32 = 30.;

/// A line view's stage column in pixels at the usual text size, and no
/// narrower: the panel's track straightened, one column per stage in
/// travel order. Drawn through [`grown`], so it stands 176 wide at the
/// usual size and grows with the text above it.
pub(crate) const LINE_COLUMN: f32 = 176.;

/// A line view's column head in rems: its name with three lines of group
/// words under it, bottom-aligned, so a column whose group wraps onto a
/// second or third line puts its rule level with a shorter group. The
/// row's rules make one straight track, as the panel's heads have it.
/// A name line with three group lines at gpui's line height,
/// 1.42 with 3 × 1.21, rounded up. A group that wants a fourth line
/// makes its own column taller, as a panel head does.
pub(crate) const LINE_HEAD: f32 = 5.2;

/// The departures board's columns in pixels at the usual text size,
/// drawn once: the expected arrival in mono, the bead's title with its
/// headcode, the platform, the line, and the remark. Drawn through
/// [`grown`], so each stands its width at the usual size and grows with
/// the text above it. Past the pane's edge the board scrolls sideways;
/// the panel fits instead. The line holds this yard's longest depot
/// names: 88 cut `yardr-hosted` even at the usual size, so 92.
pub(crate) const BOARD_EXPECTED: f32 = 80.;
pub(crate) const BOARD_BEAD: f32 = 280.;
pub(crate) const BOARD_PLATFORM: f32 = 120.;
pub(crate) const BOARD_LINE: f32 = 92.;
pub(crate) const BOARD_REMARK: f32 = 220.;

/// A column `usual` pixels wide at the usual text size: that wide at
/// smaller sizes too, and growing with the text above it, since the
/// words in it stand in rems. A column in pixels alone cut its words at
/// the larger text sizes; in rems alone it would narrow past what the
/// design draws. `usual` over the usual 16-pixel rem is its width.
pub(crate) fn grown(usual: f32) -> Div {
    div().w(rems(usual / 16.)).min_w(px(usual))
}

/// The bead drawer's width in pixels at the usual text size, drawn
/// through [`grown`]: fixed, and growing with the text above it, as a
/// line view's columns do.
pub(crate) const DRAWER_WIDTH: f32 = 320.;

/// A context drawer's width in pixels at the usual text size, drawn
/// through [`grown`]: the board's 440, room for a stage file's lines
/// and a prompt's beside the pane.
pub(crate) const CONTEXT_WIDTH: f32 = 440.;

/// Whether the window `window` pixels wide holds a context drawer
/// beside the reading pane: the pane keeps at least the drawer's own
/// width past it, as with the bead drawer. Where it does not, the
/// drawer stands over the pane's right instead: at 960 the pane is 544
/// and the drawer stands over it, at 1440 it stands beside it. `rem`
/// is the window's rem in pixels.
pub(crate) fn context_beside(window: Pixels, rem: f32) -> bool {
    let drawer = CONTEXT_WIDTH.max(CONTEXT_WIDTH / 16. * rem);
    let list = (LIST * rem / 16.).min((f32::from(window) - RAIL - 290. * rem / 16.).max(0.));
    f32::from(window) - RAIL - list - drawer >= drawer
}

/// Whether the window `window` pixels wide holds the bead drawer beside
/// the reading pane: the pane keeps at least the drawer's own width. The
/// rail is [`RAIL`] pixels, the list [`LIST`] at the usual text size and
/// capped as [`Footplate::column`] caps it (the pane keeps its 290,
/// grown), and the drawer its grown width; `rem` is the window's rem in
/// pixels.
pub(crate) fn drawer_fits(window: Pixels, rem: f32) -> bool {
    let drawer = DRAWER_WIDTH.max(DRAWER_WIDTH / 16. * rem);
    let list = (LIST * rem / 16.).min((f32::from(window) - RAIL - 290. * rem / 16.).max(0.));
    f32::from(window) - RAIL - list - drawer >= drawer
}

/// How many backlog titles a line view's backlog column lists before
/// "+N more".
pub(crate) const BACKLOG_TITLES: usize = 6;

/// The conversation's reading width: the mail, the notice and the
/// composer stand full width up to 880 pixels, centred in the pane.
pub(crate) const READING_WIDTH: f32 = 880.;

/// How far above and below its view the conversation's list measures the
/// rows it does not draw, in pixels: once measured, a row's height is kept,
/// so a view that moves a page finds the rows it moves over measured, and
/// what the page keys and the place a view is put back to count in heights
/// is exact over that distance. More than a half of the tallest view the
/// window has (`reach_top` reasons from it) and a page of it.
pub(crate) const MAIL_OVERDRAW: f32 = 1500.;

/// How many rows above the view still count as near the top of the
/// conversation, where its older mail is asked for: the view is within
/// half its height of the top and no more rows than these stand above it
/// (rows that are not measured count no height, and the rows above a view
/// that stands far down are not all measured).
pub(crate) const MAIL_NEAR_TOP: usize = 12;

/// How far a letter's body stands in from the reading column's left,
/// in rems: past the head's clock, so the clock's place is a gutter
/// the letter's own time stands in while the pointer is on it. The
/// clock says five characters at the text size; 3.5 rems clears the
/// widest of them with room past it, and the words stand roughly
/// under the sender's name. In rems because the clock in it is: a
/// gutter in pixels cut the time at the larger text sizes.
pub(crate) const LETTER_GUTTER: f32 = 3.5;

/// A thread picture's frame, in pixels: the board's 156 by 96, with the
/// control's radius and the strong border, the image scaled inside it.
pub(crate) const THREAD_PIC_W: f32 = 156.;
pub(crate) const THREAD_PIC_H: f32 = 96.;

#[cfg(test)]
mod tests {
    use super::super::ui::shorten;
    use super::*;

    #[test]
    fn flow_pane_width_tracks_the_list_cap() {
        assert_eq!(list_cap(px(624.), 16.), 270.);
        assert_eq!(pane_width(px(624.), 16.), 290.);
        assert_eq!(pane_width(px(960.), 16.), 544.);
        // Decide's column is the Agents view's 220: its dealt with rows'
        // second line shares one budget between the outcome and its detail.
        assert_eq!(row_detail_budgets("approved"), (8, 8));
        assert_eq!(row_detail_budgets("taken back by yardmaster"), (12, 4));
        assert_eq!(
            shorten("Let me edit Google Docs in place", ROW_TITLE_CHARS),
            "Let me edit Google Docs in…"
        );
    }

    /// The providers' bands stand on one line in the pane a window of 1200
    /// leaves beside the Agents view's list, and a pane at the window's
    /// floor, or the usual window's, lets them wrap; a larger text needs a
    /// wider pane. The Agents list is narrower than the modes': its pane is
    /// wider by the difference.
    #[test]
    fn the_providers_bands_stand_on_a_line_from_a_wide_pane_and_wrap_below_it() {
        let agents = |window: f32, rem: f32| pane_width_at(AGENTS_LIST, px(window), rem);
        assert!(ledger_fits(agents(1200., 16.), 16.));
        assert!(!ledger_fits(agents(WINDOW_MIN, 16.), 16.));
        assert!(!ledger_fits(agents(960., 16.), 16.));
        assert!(!ledger_fits(agents(1200., 20.), 20.));
        assert_eq!(
            agents(1200., 16.) - pane_width(px(1200.), 16.),
            LIST - AGENTS_LIST
        );
    }

    #[test]
    fn a_context_drawer_stands_beside_a_wide_pane_and_over_a_narrow_one() {
        assert!(context_beside(px(1440.), 16.));
        assert!(!context_beside(px(960.), 16.));
        assert!(!context_beside(px(624.), 16.));
    }

    #[test]
    fn flow_rows_shorten_to_the_room_and_keep_full_text_when_wide() {
        let title = "The sign-in's password label";
        let meta = "moving · 3 hours";
        let (title_budget, meta_budget) = flow_row_budgets(
            pane_width(px(624.), 16.),
            16.,
            title.chars().count(),
            meta.chars().count(),
        );
        assert_eq!(shorten(title, title_budget), "The sign-in's…");
        assert!(shorten(meta, meta_budget).ends_with('…'));

        let (title_budget, meta_budget) = flow_row_budgets(
            pane_width(px(960.), 16.),
            16.,
            title.chars().count(),
            meta.chars().count(),
        );
        assert_eq!(shorten(title, title_budget), title);
        assert_eq!(shorten(meta, meta_budget), meta);
    }

    #[test]
    fn flow_group_and_empty_stage_names_shorten_at_the_pane_edge() {
        let stage = "review-security";
        let words = "2 · mckean · waiting on a person · 0 of 1 seats";
        let (stage_budget, words_budget) = flow_group_budgets(290., 16., stage.len(), words.len());
        // The fold's chevron at the head's right end takes its room from the
        // name: three chars of it at this pane.
        assert_eq!(shorten(stage, stage_budget), "review-s…");
        assert!(shorten(words, words_budget).ends_with('…'));

        let names = "critique · ready · review-security · approved";
        let (count_budget, names_budget) = flow_empty_budgets(290., 16., 14, names.len());
        assert_eq!(shorten("6 empty stages", count_budget), "6 empty stages");
        assert!(shorten(names, names_budget).ends_with('…'));
        assert_eq!(
            shorten(stage, flow_empty_stage_budget(290., 16., stage.len())),
            stage
        );
    }

    #[test]
    fn narrow_panes_cut_the_quiet_path_and_the_head_and_mark_the_strip() {
        // Arrivals at 960: the quiet release path ends with an ellipsis,
        // and stands whole where the pane holds it.
        let path = "build › sign › decide › verify › publish › published";
        let budget = flow_quiet_path_budget(
            pane_width(px(960.), 16.),
            16.,
            path.chars().count(),
            "3 backlog".len(),
        );
        assert_eq!(shorten(path, budget), "build › sign › decide › verify › p…");
        let budget = flow_quiet_path_budget(
            pane_width(px(1440.), 16.),
            16.,
            path.chars().count(),
            "3 backlog".len(),
        );
        assert_eq!(shorten(path, budget), path);
        // Arrivals at 624: the head's name with the chip falls below
        // its floor, so the chip yields and the name is budgeted without
        // it, holding the floor; the meta stands whole throughout.
        let budget = panel_head_name_budget(
            pane_width(px(624.), 16.),
            16.,
            "default".len(),
            "store".len(),
            "2 wait on you".len(),
            "· 2 backlog".chars().count(),
        );
        assert!(budget < PANEL_HEAD_NAME_FLOOR);
        let budget = panel_head_name_budget(
            pane_width(px(624.), 16.),
            16.,
            "default".len(),
            0,
            "2 wait on you".len(),
            "· 2 backlog".chars().count(),
        );
        assert!(budget >= PANEL_HEAD_NAME_FLOOR);
        assert_eq!(shorten("default", budget), "defa…");
        // At 960 the budget with the chip holds the name whole, so the
        // chip stands.
        let budget = panel_head_name_budget(
            pane_width(px(960.), 16.),
            16.,
            "default".len(),
            "store".len(),
            "2 wait on you".len(),
            "· 2 backlog".chars().count(),
        );
        assert!(budget >= PANEL_HEAD_NAME_FLOOR);
        assert_eq!(shorten("default", budget), "default");
        // The flow list: the nine-stage track runs past the narrow pane
        // and the one-stage one stands whole; at 960 the five-stage track
        // fits, and at 624 it runs past.
        let release = [8, 4, 6, 6, 7, 9, 4, 4, 6];
        assert!(flow_strip_overflows(
            pane_width(px(624.), 16.),
            16.,
            &release
        ));
        assert!(!flow_strip_overflows(pane_width(px(624.), 16.), 16., &[7]));
        let default = [7, 6, 10, 19, 8];
        assert!(!flow_strip_overflows(
            pane_width(px(960.), 16.),
            16.,
            &default
        ));
        assert!(flow_strip_overflows(
            pane_width(px(624.), 16.),
            16.,
            &default
        ));
        assert!(!flow_strip_overflows(pane_width(px(624.), 16.), 16., &[]));
        // The Line window: the dirflow button's path ends in an ellipsis
        // at 624 and stands whole at 960; the three-cell track runs past
        // the narrow pane and fits the wide one, and one cell, or none,
        // never marks.
        let words = "dirflow (repo (directory) /home/jo/notes)";
        let dir = "/home/jo/notes";
        let budget = line_flow_dir_budget(
            pane_width(px(624.), 16.),
            16.,
            words.chars().count(),
            dir.chars().count(),
        );
        assert_eq!(budget, 0);
        assert_eq!(shorten(dir, budget), "…");
        let budget = line_flow_dir_budget(
            pane_width(px(960.), 16.),
            16.,
            words.chars().count(),
            dir.chars().count(),
        );
        assert_eq!(shorten(dir, budget), dir);
        assert!(line_track_overflows(pane_width(px(624.), 16.), 16., 3));
        assert!(!line_track_overflows(pane_width(px(960.), 16.), 16., 3));
        assert!(!line_track_overflows(pane_width(px(624.), 16.), 16., 1));
        assert!(!line_track_overflows(pane_width(px(624.), 16.), 16., 0));
        // A chip's first line, after its kind and its count: cut with an
        // ellipsis at 960 and, for the shorter kind, at 624; whole at 1440; a
        // larger text leaves it less room; and where the room is under
        // [`LINE_CHIP_FIRST_LEAST`] chars, as the prompt's chip at 624 has
        // it, the line is left out.
        let first = "Run the depot's test command before handing on.";
        let budget = |window: f32, rem: f32, kind: &str, count: &str| {
            line_chip_budget(
                pane_width(px(window), rem),
                rem,
                kind.chars().count(),
                count.chars().count(),
                first.chars().count(),
            )
        };
        let (prompt, lines) = ("Prompt · builders", "2 lines");
        assert_eq!(budget(624., 16., prompt, lines), None);
        let cut = budget(624., 16., "Stage file", "11 lines").unwrap();
        assert_eq!(shorten(first, cut), "Run the de…");
        let cut = budget(960., 16., prompt, lines).unwrap();
        assert_eq!(
            shorten(first, cut),
            "Run the depot's test command before hand…"
        );
        let whole = budget(1440., 16., prompt, lines).unwrap();
        assert_eq!(shorten(first, whole), first);
        assert!(budget(960., 20., prompt, lines).unwrap() < cut);
        // A line short enough to stand whole is never left out.
        assert_eq!(
            line_chip_budget(pane_width(px(624.), 16.), 16., 19, 7, 2),
            Some(2)
        );
    }

    /// Build's line fits its stops to the pane as the drawing does: five
    /// stages stand at its widest step in the wide pane, twelve do not fit
    /// at the least one, and the floor is one row at a fixed step that
    /// scrolls and holds two stops.
    #[test]
    fn build_fits_its_stops_to_the_pane() {
        // 1200 wide, the yardmaster's column beside: the pane is the
        // drawing's 836. Five stages stand at the widest step; eight are the
        // most that fit at the least.
        let wide = build_pane(px(1200.), 16., true);
        assert_eq!(wide, 836.);
        assert!(!build_floor(wide, 16.));
        let five = build_track(wide, 16., 5);
        assert_eq!(
            (five.left, five.step, five.width),
            (84., BUILD_STEP_MOST, wide)
        );
        assert_eq!(build_room(wide, 16.), 8);
        let seven = build_track(wide, 16., 7);
        assert!((seven.step - (836. - 116.) / 6.5).abs() < 1e-4 && seven.step > BUILD_STEP_LEAST);
        // At the usual window's 960 the column leaves the pane 596: the
        // five-stage line has its five stops' room at the least step, and
        // stands inside the pane: it does not scroll.
        let usual = build_pane(px(960.), 16., true);
        assert_eq!(usual, 596.);
        assert!(!build_floor(usual, 16.));
        assert_eq!(build_room(usual, 16.), 5);
        assert_eq!(build_track(usual, 16., 5).width, usual);
        // Twelve stops do not fit: the step stops at the least and the
        // track runs on past the pane.
        let twelve = build_track(wide, 16., 12);
        assert_eq!(twelve.step, BUILD_STEP_LEAST);
        assert!(twelve.width > wide);
        // The column stands where the pane keeps more than its floor: not
        // at the window's 624, nor up to 924, and from 925 on. A larger
        // text widens the column and the floor with it.
        assert!(!build_column_fits(px(WINDOW_MIN), 16.) && !build_column_fits(px(924.), 16.));
        assert!(build_column_fits(px(925.), 16.) && build_column_fits(px(960.), 16.));
        assert_eq!((build_column(16.), build_column(20.)), (300., 375.));
        assert!(!build_column_fits(px(1139.), 20.) && build_column_fits(px(1140.), 20.));
        // Where it does not, nothing stands beside the pane, which has all
        // the rail leaves: at the window's minimum that is the floor, 560.
        let floor = build_pane(px(WINDOW_MIN), 16., false);
        assert_eq!(floor, 560.);
        assert!(build_floor(floor, 16.));
        assert!(!build_floor(build_pane(px(700.), 16., false), 16.));
        assert!(build_floor(700., 20.) && !build_floor(701., 20.));
        // At the floor: a fixed step, the five stops of the drawing's floor
        // shot, a line of five that stands inside the pane and one of six
        // that scrolls.
        assert_eq!(build_room(floor, 16.), 5);
        let track = build_track(floor, 16., 5);
        assert_eq!((track.left, track.step), (56., BUILD_STEP_FLOOR));
        assert_eq!(track.width, floor);
        assert!(build_track(floor, 16., 6).width > floor);
        assert_eq!(build_track(floor, 16., 1).width, floor);
        // The names under a disc are cut to the step and to the text.
        assert_eq!(build_name_budget(BUILD_STEP_LEAST, 16.), 9);
        assert_eq!(build_who_budget(BUILD_STEP_LEAST, 16.), 11);
        assert_eq!(build_who_budget(BUILD_STEP_MOST, 16.), 18);
        assert!(build_name_budget(BUILD_STEP_MOST, 16.) >= "review-security".len());
        assert!(build_who_budget(BUILD_STEP_MOST, 16.) >= "scripts/assemble".len());
        assert!(build_name_budget(BUILD_STEP_MOST, 24.) < build_name_budget(BUILD_STEP_MOST, 16.));
    }

    /// The panel and the sheet stand in from the pane's sides as the
    /// drawing has them, and give up what the pane cannot spare: 40 each
    /// side in a wide pane and 16 in one under 600, the sheet at its
    /// drawing's 756 at the most, and the notch under the disc, held clear
    /// of the corners wherever the track is scrolled to.
    #[test]
    fn build_panel_and_sheet_stand_in_from_the_pane() {
        assert_eq!(build_margin(836.), 40.);
        assert_eq!(build_margin(600.), 40.);
        assert_eq!(build_margin(599.), 16.);
        assert_eq!(build_margin(290.), 16.);
        // The drawing's pane is 836: its sheet is the 756 it names. A pane
        // of 784, the usual 1200's, leaves 704, and a wider one stops at 756.
        assert_eq!(build_sheet_wide(836.), 756.);
        assert_eq!(build_sheet_wide(784.), 704.);
        assert_eq!(build_sheet_wide(1236.), 756.);
        assert_eq!(build_sheet_wide(400.), 368.);
        assert_eq!(build_sheet_wide(10.), 0.);
        // The notch is the disc's centre less the margin, and moves with the
        // track where a run opened on it is scrolled.
        assert_eq!(build_notch(400., 0., 836.), 360.);
        assert_eq!(build_notch(400., -100., 836.), 260.);
        // The first stop of a line at the drawing's pane is 44 in, and a
        // disc under the margin or past the panel's end is held clear of
        // both ends of the panel.
        assert_eq!(build_notch(84., 0., 836.), 44.);
        assert_eq!(build_notch(40., 0., 836.), 20.);
        assert_eq!(build_notch(836., 0., 836.), 756. - 20.);
        assert_eq!(build_notch(100., -400., 836.), 20.);
    }

    /// The panel's two texts stand side by side where each has its 240 and
    /// the 24 between them, and one under the other where it has not: at the
    /// usual 1200 window's pane, at the narrowest pane that keeps its 16
    /// margins, and not on the floor's page. A person's members, 200 across,
    /// leave the stage file the same 240.
    #[test]
    fn build_panel_sets_its_columns_side_by_side_where_they_fit() {
        assert_eq!(build_panel_inner(784., false), 670.);
        assert_eq!(build_panel_inner(290., true), 258.);
        assert_eq!(build_panel_inner(584., false), 518.);
        // The usual 1200 window's panel holds two columns of 323, and the
        // narrowest pane that keeps its 16 margins two of 247.
        assert_eq!(build_widths(670., None), Some((323., 323.)));
        assert_eq!(build_widths(518., None), Some((247., 247.)));
        assert_eq!(build_widths(258., None), None);
        assert!(build_widths(503., None).is_none());
        assert_eq!(build_widths(504., None), Some((240., 240.)));
        // A person's members keep their 200, and the stage file has the rest.
        assert_eq!(
            build_widths(670., Some(BUILD_MEMBERS_WIDE)),
            Some((200., 446.))
        );
        assert!(build_widths(463., Some(BUILD_MEMBERS_WIDE)).is_none());
        assert_eq!(
            build_widths(464., Some(BUILD_MEMBERS_WIDE)),
            Some((200., 240.))
        );
        // The head: one row where who works the stage has its 120 beside the
        // name and the tiles (632), the pair of them above who works it
        // where they fit (488), else each on its own.
        assert_eq!(build_head(670.), BuildHead::Row);
        assert_eq!(build_head(632.), BuildHead::Row);
        assert_eq!(build_head(631.), BuildHead::Pair);
        assert_eq!(build_head(488.), BuildHead::Pair);
        assert_eq!(build_head(487.), BuildHead::Stack);
        assert_eq!(build_head(258.), BuildHead::Stack);
    }

    /// The curves under the track stack in levels so that none runs over
    /// another: nested ones stand above the longer, ones side by side share
    /// a level, and ones that cross take a level each.
    #[test]
    fn build_stacks_its_curves_in_levels() {
        assert_eq!(build_levels(&[]), Vec::<usize>::new());
        // Nested: the short one is at the track, the long one under it.
        assert_eq!(build_levels(&[(0., 400.), (100., 200.)]), vec![1, 0]);
        // Side by side, and meeting at an end, share level 0.
        assert_eq!(
            build_levels(&[(0., 100.), (100., 200.), (300., 400.)]),
            vec![0, 0, 0]
        );
        // Crossing: each takes its own level, the shorter first.
        assert_eq!(build_levels(&[(0., 200.), (100., 250.)]), vec![1, 0]);
        // Three nested stand three deep, in any order given.
        assert_eq!(
            build_levels(&[(0., 500.), (100., 300.), (150., 200.)]),
            vec![2, 1, 0]
        );
        assert_eq!(
            build_levels(&[(150., 200.), (0., 500.), (100., 300.)]),
            vec![0, 2, 1]
        );
    }

    #[test]
    fn flow_budgets_account_for_the_ellipsis_at_large_text_sizes() {
        let (stage_budget, words_budget) = flow_group_budgets(400., 36., 15, 48);
        assert!(stage_budget <= 15);
        assert!(words_budget < 48);

        let (title_budget, meta_budget) = flow_row_budgets(400., 36., 28, 16);
        assert!(title_budget < 28);
        assert!(meta_budget < 16);
    }
}
