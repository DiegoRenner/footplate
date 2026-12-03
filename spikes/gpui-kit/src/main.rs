//! A throwaway spike for bead footplate-pcn8: one window drawn with
//! gpui-kit 0.12.0's own components, to lay beside footplate's.
//!
//! It draws an agent group's Edit… panel as footplate has it (the fields of
//! `edit_panel` in footplate's `src/window/agents.rs`: Model and Login each a
//! Select, Effort a field, At once a stepper, the prompt's path read only,
//! the changes at the foot with the weight line, Cancel and Save), a virtual
//! list of 2,000 rows of mixed height, and one each of a text input, a
//! switch, a menu, a primary button and a plain button. The data is made up
//! here. The kit's components stand as they come: the only thing given to
//! them is a theme carrying footplate's palette and faces (`docs/look.md`),
//! as far as the kit's theme takes them. Nothing here is footplate's product.
//!
//! `L` and `D` (or the segmented control at the top) switch light and dark;
//! `SPIKE_LOOK=dark` opens it dark and `SPIKE_SCROLL=middle` opens the list
//! scrolled to its middle, for the shots.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::component::{
    ActiveTheme, IndexPath, Selectable, Sizable, StyledExt, VirtualListScrollHandle,
    button::{Button, ButtonGroup, ButtonVariants},
    h_flex,
    input::{Input, InputState, NumberInput},
    menu::{DropdownMenu, PopupMenuItem},
    select::{Select, SelectState},
    switch::Switch,
    theme::{Theme, ThemeConfig, ThemeMode},
    v_flex, v_virtual_list,
};
use gpui_kit::*;

/// The models the Model Select lists: the harness's default first, as
/// footplate's `model_choices` has it, then what a harness's agent lists.
const MODELS: [&str; 10] = [
    "harness default",
    "claude-opus-5-5",
    "claude-sonnet-5-5",
    "claude-haiku-5-5",
    "claude-fable-5-1",
    "claude-opus-4-1",
    "claude-sonnet-4-5",
    "gpt-5.2-codex",
    "gpt-5.2",
    "o4-mini",
];

/// Who a group's sessions log in as: the yard's own, then its people.
const LOGINS: [&str; 4] = ["the yard's", "mckean", "jo", "ana"];

/// footplate's weight line (`WEIGHT_LINE` in agents.rs).
const WEIGHT_LINE: &str = "code: changes what each session the group starts runs";

/// How many rows the virtual list holds.
const ROWS: usize = 2_000;

/// footplate's palette (`docs/look.md`, `src/theme.rs`) as the kit's theme
/// file takes it, light then dark. Each key is the kit's; the value is the
/// footplate token named beside it in `docs/design/2026-12-03-gpui-kit-spike.md`.
/// The fonts are footplate's: the system face for text and Menlo for code,
/// at the 16 px rem whose code role is 12. The radius is the control's 6
/// and the card's 8.
const FOOTPLATE_THEMES: &str = r##"{
  "name": "footplate",
  "themes": [
    {
      "name": "footplate light",
      "mode": "light",
      "font.size": 16,
      "font.family": ".SystemUIFont",
      "mono_font.family": "Menlo",
      "mono_font.size": 12,
      "radius": 6,
      "radius.lg": 8,
      "colors": {
        "background": "#F7F7F6",
        "foreground": "#22242A",
        "border": "#E2E2DF",
        "input.border": "#E2E2DF",
        "muted.background": "#EDEDEB",
        "muted.foreground": "#5B5E64",
        "accent.background": "#E2E2DF",
        "accent.foreground": "#22242A",
        "popover.background": "#FFFFFF",
        "popover.foreground": "#22242A",
        "primary.background": "#B54E22",
        "primary.hover.background": "#C0552A",
        "primary.active.background": "#8F3C19",
        "primary.foreground": "#FFFFFF",
        "secondary.background": "#FFFFFF",
        "secondary.hover.background": "#E2E2DF",
        "secondary.active.background": "#CFCFCB",
        "secondary.foreground": "#22242A",
        "danger.background": "#B3382C",
        "danger.foreground": "#FFFFFF",
        "success.background": "#1F9A60",
        "success.foreground": "#FFFFFF",
        "link": "#1A56C8",
        "link.hover": "#1A56C8",
        "link.active": "#1A56C8",
        "ring": "#D3602F",
        "caret": "#22242A",
        "list.background": "#F7F7F6",
        "list.hover.background": "#EDEDEB",
        "list.active.background": "#E2E2DF",
        "list.active.border": "#D3602F",
        "list.even.background": "#F7F7F6",
        "switch.background": "#CFCFCB",
        "switch.thumb.background": "#FFFFFF",
        "sidebar.background": "#EDEDEB",
        "sidebar.foreground": "#22242A",
        "sidebar.border": "#E2E2DF",
        "title_bar.background": "#F7F7F6",
        "title_bar.border": "#E2E2DF",
        "scrollbar.thumb.background": "#CFCFCB",
        "scrollbar.thumb.hover.background": "#5B5E64",
        "selection.background": "#D3602F55"
      }
    },
    {
      "name": "footplate dark",
      "mode": "dark",
      "font.size": 16,
      "font.family": ".SystemUIFont",
      "mono_font.family": "Menlo",
      "mono_font.size": 12,
      "radius": 6,
      "radius.lg": 8,
      "colors": {
        "background": "#161718",
        "foreground": "#E3E5E8",
        "border": "#27282B",
        "input.border": "#27282B",
        "muted.background": "#101112",
        "muted.foreground": "#ABADB0",
        "accent.background": "#2A2B2E",
        "accent.foreground": "#E3E5E8",
        "popover.background": "#1C1D1F",
        "popover.foreground": "#E3E5E8",
        "primary.background": "#B54E22",
        "primary.hover.background": "#C0552A",
        "primary.active.background": "#8F3C19",
        "primary.foreground": "#FFFFFF",
        "secondary.background": "#1C1D1F",
        "secondary.hover.background": "#2A2B2E",
        "secondary.active.background": "#333538",
        "secondary.foreground": "#E3E5E8",
        "danger.background": "#E5675A",
        "danger.foreground": "#161718",
        "success.background": "#4CC38A",
        "success.foreground": "#161718",
        "link": "#7AA2F7",
        "link.hover": "#7AA2F7",
        "link.active": "#7AA2F7",
        "ring": "#D3602F",
        "caret": "#E3E5E8",
        "list.background": "#161718",
        "list.hover.background": "#1C1D1F",
        "list.active.background": "#2A2B2E",
        "list.active.border": "#D3602F",
        "list.even.background": "#161718",
        "switch.background": "#333538",
        "switch.thumb.background": "#FFFFFF",
        "sidebar.background": "#101112",
        "sidebar.foreground": "#E3E5E8",
        "sidebar.border": "#27282B",
        "title_bar.background": "#161718",
        "title_bar.border": "#27282B",
        "scrollbar.thumb.background": "#333538",
        "scrollbar.thumb.hover.background": "#ABADB0",
        "selection.background": "#D3602F55"
      }
    }
  ]
}"##;

actions!(spike, [Light, Dark]);

struct Spike {
    model: Entity<SelectState<Vec<SharedString>>>,
    login: Entity<SelectState<Vec<SharedString>>>,
    effort: Entity<InputState>,
    at_once: Entity<InputState>,
    search: Entity<InputState>,
    paused: bool,
    rows: Rc<Vec<Size<Pixels>>>,
    scroll: VirtualListScrollHandle,
    /// Where the Model field stood in the last frame, for `SPIKE_OPEN`.
    model_at: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl Spike {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let models: Vec<SharedString> = MODELS.iter().map(|m| SharedString::from(*m)).collect();
        let logins: Vec<SharedString> = LOGINS.iter().map(|m| SharedString::from(*m)).collect();
        let model = cx.new(|cx| SelectState::new(models, Some(IndexPath::new(1)), window, cx));
        let login = cx.new(|cx| SelectState::new(logins, Some(IndexPath::new(0)), window, cx));
        let effort = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("harness default")
                .default_value("high")
        });
        let at_once = cx.new(|cx| InputState::new(window, cx).default_value("3"));
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Find a bead…"));
        // Mixed heights, made up and fixed: the kit's virtual list is told
        // each row's size before it draws (it measures nothing itself).
        let rows = Rc::new(
            (0..ROWS)
                .map(|i| size(px(0.), px(row_height(i))))
                .collect::<Vec<_>>(),
        );
        let scroll = VirtualListScrollHandle::new();
        if std::env::var("SPIKE_SCROLL").as_deref() == Ok("middle") {
            scroll.scroll_to_item(ROWS / 2, ScrollStrategy::Top);
        }
        Self {
            model,
            login,
            effort,
            at_once,
            search,
            paused: false,
            rows,
            scroll,
            model_at: Rc::new(Cell::new(None)),
        }
    }

    /// For the shots: press the Model field as a pointer would, once it has
    /// been drawn, since the kit's Select opens on a press alone.
    fn press_model(&self, window: &mut Window, cx: &mut Context<Self>) {
        let at = self.model_at.clone();
        cx.spawn_in(window, async move |this, cx| {
            // The first frames lay the panel out before the fonts settle,
            // and a view that did not change replays its last paint without
            // running the canvas again: redraw, then read where it stands.
            cx.background_executor()
                .timer(Duration::from_millis(800))
                .await;
            let _ = this.update(cx, |_, cx| cx.notify());
            cx.background_executor()
                .timer(Duration::from_millis(300))
                .await;
            let _ = cx.update(|window, cx| {
                let Some(bounds) = at.get() else { return };
                // The canvas reads the field 32 px below where it is drawn
                // and hit (seen on macOS, not understood: the design note
                // says so), so the press goes that much higher.
                let position = bounds.center() - point(px(0.), px(32.));
                eprintln!("spike: pressing the Model field at {position:?} in {bounds:?}");
                window.dispatch_event(
                    PlatformInput::MouseDown(MouseDownEvent {
                        button: MouseButton::Left,
                        position,
                        modifiers: Modifiers::default(),
                        click_count: 1,
                        first_mouse: false,
                    }),
                    cx,
                );
                window.dispatch_event(
                    PlatformInput::MouseUp(MouseUpEvent {
                        button: MouseButton::Left,
                        position,
                        modifiers: Modifiers::default(),
                        click_count: 1,
                    }),
                    cx,
                );
            });
        })
        .detach();
    }

    fn look(&mut self, mode: ThemeMode, window: &mut Window, cx: &mut Context<Self>) {
        Theme::change(mode, Some(window), cx);
        cx.notify();
    }

    /// The Edit… panel: the fields of footplate's `edit_panel`, each a label
    /// beside its control, then the foot.
    fn edit_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let line = |label: &'static str, control: AnyElement| {
            h_flex()
                .gap_3()
                .items_center()
                .child(
                    div()
                        .w(px(72.))
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(label),
                )
                .child(div().flex_1().child(control))
        };
        v_flex()
            .id("edit panel")
            .w(px(380.))
            .gap_2()
            .p_4()
            .bg(theme.popover)
            .border_1()
            .border_color(theme.border)
            .rounded(theme.radius_lg)
            .child(div().font_semibold().child("Edit builders"))
            .child(line(
                "Model",
                div()
                    .relative()
                    .child(Select::new(&self.model))
                    .child({
                        let at = self.model_at.clone();
                        canvas(move |bounds, _, _| at.set(Some(bounds)), |_, _, _, _| {})
                            .absolute()
                            .size_full()
                    })
                    .into_any_element(),
            ))
            .child(line("Effort", Input::new(&self.effort).into_any_element()))
            .child(line(
                "At once",
                NumberInput::new(&self.at_once).into_any_element(),
            ))
            .child(line("Login", Select::new(&self.login).into_any_element()))
            .child(line(
                "Prompt",
                div()
                    .font_family(theme.mono_font_family.clone())
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child("prompts/builder.md")
                    .into_any_element(),
            ))
            .child(div().h(px(1.)).bg(theme.border))
            .child(
                div()
                    .font_family(theme.mono_font_family.clone())
                    .text_xs()
                    .child("Model  claude-sonnet-5-5 → claude-opus-5-5"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(WEIGHT_LINE),
            )
            .child(
                h_flex()
                    .justify_end()
                    .gap_2()
                    .child(Button::new("cancel").label("Cancel"))
                    .child(Button::new("save").primary().label("Save")),
            )
    }

    /// One each of the controls the bead names: a text input, a switch, a
    /// menu, a primary and a plain button.
    fn controls(&self, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .gap_3()
            .items_center()
            .flex_wrap()
            .child(div().w(px(200.)).child(Input::new(&self.search)))
            .child(
                Switch::new("paused")
                    .checked(!self.paused)
                    .label("Running")
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.paused = !*checked;
                        cx.notify();
                    })),
            )
            .child(Button::new("dots").label("⋯").dropdown_menu(|menu, _, _| {
                menu.item(PopupMenuItem::new("Edit…"))
                    .item(PopupMenuItem::new("Copy command"))
                    .separator()
                    .item(PopupMenuItem::new("Delete route…").danger())
            }))
            .child(Button::new("primary").primary().label("Save"))
            .child(Button::new("plain").label("Cancel"))
    }

    fn list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        v_virtual_list(
            cx.entity(),
            "rows",
            self.rows.clone(),
            move |this, range, _, _| {
                range
                    .map(|i| {
                        let height = this.rows[i].height;
                        let lines = lines_of(i);
                        v_flex()
                            .w_full()
                            .h(height)
                            .px_3()
                            .justify_center()
                            .border_b_1()
                            .border_color(theme.border)
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(
                                        div()
                                            .font_family(theme.mono_font_family.clone())
                                            .text_xs()
                                            .text_color(theme.muted_foreground)
                                            .child(format!("footplate-{i:04}")),
                                    )
                                    .child(div().text_sm().child(TITLES[i % TITLES.len()])),
                            )
                            .children((1..lines).map(|n| {
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child(format!("line {n} of row {i}"))
                            }))
                    })
                    .collect()
            },
        )
        .track_scroll(&self.scroll)
        .flex_1()
    }
}

const TITLES: [&str; 5] = [
    "Agents: a group's Edit panel",
    "Decide: the asks stand first",
    "Build: a stage file edited in place",
    "Routing: a route's ladder",
    "Providers: usage windows",
];

/// How many lines row `i` holds, one to four, so the heights mix.
fn lines_of(i: usize) -> usize {
    1 + (i * 7 + i / 3) % 4
}

fn row_height(i: usize) -> f32 {
    20. + 18. * lines_of(i) as f32
}

impl Render for Spike {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        let theme = cx.theme().clone();
        let _ = window;
        h_flex()
            .size_full()
            .on_action(
                cx.listener(|this, _: &Light, window, cx| this.look(ThemeMode::Light, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &Dark, window, cx| this.look(ThemeMode::Dark, window, cx)),
            )
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(theme.font_family.clone())
            .child(
                v_flex()
                    .w(px(440.))
                    .h_full()
                    .gap_4()
                    .p_4()
                    .pt(px(36.))
                    .border_r_1()
                    .border_color(theme.border)
                    .child(
                        ButtonGroup::new("look")
                            .small()
                            .child(Button::new("light").label("Light").selected(!dark))
                            .child(Button::new("dark").label("Dark").selected(dark))
                            .on_click(cx.listener(|this, picked: &Vec<usize>, window, cx| {
                                let mode = match picked.first() {
                                    Some(1) => ThemeMode::Dark,
                                    _ => ThemeMode::Light,
                                };
                                this.look(mode, window, cx)
                            })),
                    )
                    .child(self.controls(cx))
                    // The panel stands low in the window, so that its Model
                    // list opens near the lower edge.
                    .child(div().flex_1())
                    .child(self.edit_panel(cx)),
            )
            .child(v_flex().flex_1().h_full().pt(px(28.)).child(self.list(cx)))
    }
}

fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        let mut themes: Vec<Rc<ThemeConfig>> = Vec::new();
        {
            let registry = gpui_kit::component::theme::ThemeRegistry::global_mut(cx);
            registry
                .load_themes_from_str(FOOTPLATE_THEMES)
                .expect("footplate's theme file parses");
            for name in ["footplate light", "footplate dark"] {
                themes.push(registry.themes()[name].clone());
            }
        }
        Theme::update(cx, |theme| {
            theme.light_theme = themes[0].clone();
            theme.dark_theme = themes[1].clone();
        });
        let mode = match std::env::var("SPIKE_LOOK").as_deref() {
            Ok("dark") => ThemeMode::Dark,
            _ => ThemeMode::Light,
        };
        Theme::change(mode, None, cx);
        cx.bind_keys([
            KeyBinding::new("l", Light, None),
            KeyBinding::new("d", Dark, None),
        ]);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(960.), px(640.)),
                cx,
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some("gpui-kit spike".into()),
                appears_transparent: true,
                traffic_light_position: Some(point(px(12.), px(12.))),
            }),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| {
                let spike = Spike::new(window, cx);
                if std::env::var("SPIKE_OPEN").as_deref() == Ok("model") {
                    spike.press_model(window, cx);
                }
                spike
            })
        })
        .expect("the window opens");
        cx.activate(true);
    });
}
