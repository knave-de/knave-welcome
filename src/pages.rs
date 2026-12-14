use knave_config::{
    ChromaPreference, ContrastPreference, Theme as ConfigTheme,
    bar::BarPosition,
    gesture::{GestureAction, GestureDirection},
};
use knave_ui::{HeadingLevel, ImageFit, ImageStyle, UiImage, toolkit::*};

use crate::{
    DISPLAY_VERSION, assets,
    config::WelcomeSettings,
    live::LiveChecklist,
    shortcuts::{ShortcutGroup, ShortcutRow, ShortcutsCatalog},
};

pub const STEP_COUNT: usize = 5;

pub const STEP_BASE: u64 = 10;
pub const BTN_SKIP_CLOSE: u64 = 21;
pub const BTN_BACK: u64 = 23;
pub const BTN_NEXT_FINISH: u64 = 24;
pub const PAGE_SCROLL_BASE: u64 = 100;
pub const SHOW_ALL_EXPANDER: u64 = 200;
pub const SHOW_ALL_DISCLOSURE: u64 = 201;
pub const SHOW_ALL_BODY: u64 = 202;

pub const THEME_MODE_BASE: u64 = 300;
pub const CONTRAST_BASE: u64 = 310;
pub const CHROMA_BASE: u64 = 320;
pub const MODKEY_BASE: u64 = 330;
pub const BTN_RESET_DEFAULTS: u64 = 340;
pub const BTN_OPEN_SETTINGS: u64 = 341;

pub const LINK_GETTING_STARTED: u64 = 400;
pub const LINK_SHORTCUTS: u64 = 401;
pub const LINK_CONFIG: u64 = 402;
pub const LINK_GITHUB: u64 = 403;

const ROOT_ID: u64 = 1;
const HEADER_ID: u64 = 2;
const HEADER_GRID_ID: u64 = 3;
const FOOTER_ID: u64 = 20;
const STEP_COUNTER_ID: u64 = 22;

const STEP_LABELS: [&str; STEP_COUNT] = [
    "1  Welcome",
    "2  Navigation",
    "3  Windows",
    "4  Customise",
    "5  Help",
];

pub const STYLESHEET: &str = "
.welcome-header {
    background-color: var(--surface-raised);
    border-bottom: 1px solid var(--border);
    padding: 10px 20px;
}
.step-pill {
    text-align: center;
    padding: 7px 10px;
    border-radius: 8px;
    font-size: 13px;
    font-weight: 500;
}
.step-pill:selected, .option-pill:selected {
    background-color: var(--surface-selected);
    border: 1px solid var(--accent);
    font-weight: 600;
}
.welcome-footer {
    background-color: var(--surface-raised);
    border-top: 1px solid var(--border);
    padding: 12px 20px;
}
.welcome-card {
    background-color: var(--surface-raised);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 12px 16px;
}
.hero-card {
    background-color: var(--surface-raised);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 16px 20px;
}
.live-card {
    background-color: var(--surface);
    border: 1px solid var(--border-strong);
    border-radius: 12px;
    padding: 11px 16px;
}
.muted {
    color: var(--text-secondary);
    font-size: 13px;
    line-height: 19px;
}
.version-badge {
    background-color: var(--surface-sunken);
    border: 1px solid var(--border);
    border-radius: 999px;
    padding: 3px 10px;
    font-size: 12px;
    color: var(--text-secondary);
}
.kbd-badge {
    background-color: var(--surface-sunken);
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    padding: 3px 8px;
    font-weight: 600;
    font-size: 12px;
}
.custom-pill {
    background-color: var(--surface-selected);
    border: 1px solid var(--accent);
    border-radius: 999px;
    padding: 2px 8px;
    font-size: 11px;
    font-weight: 600;
    color: var(--text-accent);
}
.check-done {
    color: var(--success);
    font-weight: 700;
}
.check-pending {
    color: var(--text-secondary);
}
.shortcut-row {
    background-color: var(--surface);
    border-radius: 8px;
    padding: 8px 12px;
}
.diagram-frame {
    background-color: var(--surface-sunken);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 10px;
}
.diagram-master {
    background-color: var(--surface-selected);
    border: 1px solid var(--accent);
    border-radius: 8px;
    padding: 10px;
}
.diagram-tile {
    background-color: var(--surface-raised);
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    padding: 8px;
}
.option-pill {
    text-align: center;
    padding: 7px 12px;
    border-radius: 8px;
}
.status-notice {
    color: var(--text-accent);
    font-size: 13px;
}
.status-error {
    color: var(--warning);
    font-size: 13px;
}
.section-label {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-secondary);
}
";

pub struct PageView<'a> {
    pub page: usize,
    pub first_login: bool,
    pub light_theme: bool,
    pub settings: &'a WelcomeSettings,
    pub shortcuts: &'a ShortcutsCatalog,
    pub live: &'a LiveChecklist,
    pub show_all_shortcuts: bool,
    pub status: Option<&'a str>,
    pub status_is_error: bool,
    pub config_warning: Option<&'a str>,
    pub logo_dark: Option<&'a UiImage>,
    pub logo_light: Option<&'a UiImage>,
}

struct IdGen(u64);

impl IdGen {
    fn new() -> Self {
        Self(1000)
    }

    fn next(&mut self) -> u64 {
        let id = self.0;
        self.0 += 1;
        id
    }
}

pub fn build_scene_root(view: &PageView<'_>) -> Element {
    let mut ids = IdGen::new();

    let header = Element::new(HEADER_ID, Widget::Panel)
        .class("welcome-header")
        .layout(Layout::new().align(Align::Center))
        .children(vec![
            Element::new(HEADER_GRID_ID, Widget::Panel)
                .without_surface()
                .layout(Layout {
                    width: Length::Fill,
                    max_width: Some(780.0),
                    flow: Flow::Grid {
                        columns: STEP_COUNT,
                    },
                    gap: 8.0,
                    ..Default::default()
                })
                .children(
                    STEP_LABELS
                        .iter()
                        .enumerate()
                        .map(|(index, label)| {
                            Element::new(
                                STEP_BASE + index as u64,
                                Widget::Selectable {
                                    label: (*label).into(),
                                    selected: index == view.page,
                                },
                            )
                            .class("step-pill")
                        })
                        .collect(),
                ),
        ]);

    let body = match view.page {
        0 => page_welcome(&mut ids, view),
        1 => page_navigation(&mut ids, view),
        2 => page_windows(&mut ids, view),
        3 => page_customise(&mut ids, view),
        _ => page_help(&mut ids, view),
    };

    let scroll = Element::new(PAGE_SCROLL_BASE + view.page as u64, Widget::Scroll)
        .layout(Layout {
            width: Length::Fill,
            height: Length::Fill,
            align: Align::Center,
            padding_edges: Some(Insets::symmetric(12.0, 20.0)),
            ..Default::default()
        })
        .children(vec![
            Element::new(ids.next(), Widget::Panel)
                .without_surface()
                .layout(Layout {
                    width: Length::Fill,
                    max_width: Some(780.0),
                    gap: 10.0,
                    ..Default::default()
                })
                .children(body),
        ]);

    let skip_label = if view.first_login { "Skip" } else { "Close" };
    let mut back_btn = Element::action_button(BTN_BACK, "Back", ButtonVariant::Secondary)
        .layout(Layout::new().width(Length::Px(96.0)));
    back_btn.enabled = view.page > 0;
    let next_label = if view.page + 1 == STEP_COUNT {
        "Finish"
    } else {
        "Next"
    };

    let footer = Element::new(FOOTER_ID, Widget::Panel)
        .class("welcome-footer")
        .layout(Layout::new().align(Align::Center))
        .children(vec![
            Element::new(ids.next(), Widget::Panel)
                .without_surface()
                .layout(Layout {
                    width: Length::Fill,
                    max_width: Some(780.0),
                    flow: Flow::Row,
                    align: Align::Center,
                    gap: 10.0,
                    ..Default::default()
                })
                .children(vec![
                    Element::action_button(BTN_SKIP_CLOSE, skip_label, ButtonVariant::Ghost)
                        .layout(Layout::new().width(Length::Px(96.0))),
                    Element::spacer(ids.next())
                        .layout(Layout::new().width(Length::Fill).height(Length::Px(1.0))),
                    Element::caption(
                        STEP_COUNTER_ID,
                        format!("Step {} of {}", view.page + 1, STEP_COUNT),
                    )
                    .class("muted"),
                    Element::spacer(ids.next())
                        .layout(Layout::new().width(Length::Fill).height(Length::Px(1.0))),
                    back_btn,
                    Element::action_button(BTN_NEXT_FINISH, next_label, ButtonVariant::Primary)
                        .layout(Layout::new().width(Length::Px(104.0))),
                ]),
        ]);

    Element::new(ROOT_ID, Widget::Panel)
        .layout(Layout {
            width: Length::Fill,
            height: Length::Fill,
            gap: 0.0,
            ..Default::default()
        })
        .children(vec![header, scroll, footer])
}

fn page_welcome(ids: &mut IdGen, view: &PageView<'_>) -> Vec<Element> {
    let logo = if view.light_theme {
        view.logo_light.or(view.logo_dark).cloned()
    } else {
        view.logo_dark.or(view.logo_light).cloned()
    }
    .or_else(|| assets::logo_image(view.light_theme));

    let mut hero_children = Vec::new();
    if let Some(image) = logo {
        hero_children.push(
            Element::new(
                ids.next(),
                Widget::Image(
                    image,
                    ImageStyle {
                        fit: ImageFit::Contain,
                        opacity: 1.0,
                        corner_radius: 0.0,
                    },
                ),
            )
            .layout(
                Layout::new()
                    .width(Length::Px(72.0))
                    .height(Length::Px(72.0)),
            ),
        );
    }
    hero_children.push(Element::heading(
        ids.next(),
        "Welcome to Knave",
        HeadingLevel::H1,
    ));
    hero_children.push(
        Element::new(
            ids.next(),
            Widget::Text(
                "A focused tiling Wayland desktop designed for keyboard speed, calm workspaces, and clean defaults."
                    .into(),
            ),
        )
        .class("muted")
        .layout(Layout::new().max_width(540.0)),
    );
    hero_children.push(
        Element::badge(ids.next(), format!("Knave Welcome {DISPLAY_VERSION}"))
            .class("version-badge"),
    );

    let hero = Element::new(ids.next(), Widget::Panel)
        .class("hero-card")
        .layout(Layout {
            flow: Flow::Column,
            align: Align::Center,
            gap: 8.0,
            ..Default::default()
        })
        .children(hero_children);

    let overview_grid = Element::new(ids.next(), Widget::Panel)
        .without_surface()
        .layout(Layout {
            flow: Flow::Grid { columns: 2 },
            gap: 10.0,
            ..Default::default()
        })
        .children(vec![
            summary_card(
                ids,
                "Desktop navigation",
                "Open Overview to launch apps, switch workspaces, and check status controls.",
            ),
            summary_card(
                ids,
                "Windows & shortcuts",
                "Master-stack tiling with your real active shortcuts ready at a glance.",
            ),
            summary_card(
                ids,
                "Optional customisation",
                "Pick light or dark appearance and choose Super or Alt as your main modifier.",
            ),
            summary_card(
                ids,
                "Help & resources",
                "Browse documentation and shortcuts anytime, or reopen this guide from Overview.",
            ),
        ]);

    let footer_hint = Element::caption(
        ids.next(),
        "Use Back and Next or Left/Right arrow keys to move through the guide. Skip anytime — you can reopen Knave Welcome from Overview whenever you want.",
    )
    .class("muted");

    vec![hero, overview_grid, footer_hint]
}

fn page_navigation(ids: &mut IdGen, view: &PageView<'_>) -> Vec<Element> {
    let overview_key = view
        .shortcuts
        .keys_for("toggle-overview", &[])
        .unwrap_or(("Super", false));
    let prev_ws = view
        .shortcuts
        .keys_for("previous-workspace", &[])
        .map(|(k, c)| (k.to_string(), c));
    let next_ws = view
        .shortcuts
        .keys_for("next-workspace", &[])
        .map(|(k, c)| (k.to_string(), c));
    let ws_arrow_keys = match (prev_ws, next_ws) {
        (Some((p, pc)), Some((n, nc))) => (format!("{p} / {n}"), pc || nc),
        _ => (
            format!(
                "{}+Left / {}+Right",
                view.shortcuts.modkey, view.shortcuts.modkey
            ),
            false,
        ),
    };
    let last_ws = view
        .shortcuts
        .keys_for("last-workspace", &[])
        .unwrap_or(("Super+`", false));

    let header = page_heading(
        ids,
        "Desktop navigation",
        "Move smoothly between Overview, workspaces, status controls, and touchpad gestures.",
    );

    let live_status = if view.live.connected {
        "Live desktop connected — try these actions now:"
    } else {
        "Live checks activate automatically when running inside a Knave session:"
    };

    let live_card = Element::new(ids.next(), Widget::Panel)
        .class("live-card")
        .layout(Layout::new().gap(8.0))
        .children(vec![
            Element::new(ids.next(), Widget::Panel)
                .without_surface()
                .layout(Layout {
                    flow: Flow::Row,
                    align: Align::Center,
                    justify: Justify::SpaceBetween,
                    ..Default::default()
                })
                .children(vec![
                    Element::heading(ids.next(), "Try it live", HeadingLevel::H3),
                    Element::caption(ids.next(), live_status).class("muted"),
                ]),
            live_check_row(
                ids,
                view.live.tried_overview,
                "Open Overview & app launcher",
                overview_key.0,
                overview_key.1,
            ),
            live_check_row(
                ids,
                view.live.tried_workspace_switch,
                "Switch to another workspace",
                &ws_arrow_keys.0,
                ws_arrow_keys.1,
            ),
        ]);

    let bar_position = match view.settings.bar_position {
        BarPosition::Top => "top edge",
        BarPosition::Bottom => "bottom edge",
    };

    let gesture_text = describe_gestures(view.settings);

    let cards = Element::new(ids.next(), Widget::Panel)
        .without_surface()
        .layout(Layout {
            flow: Flow::Grid { columns: 2 },
            gap: 12.0,
            ..Default::default()
        })
        .children(vec![
            feature_card(
                ids,
                "Overview & launcher",
                "Search installed apps, inspect workspace previews, drag windows between workspaces, or click the pinned dock.",
                Some((overview_key.0, overview_key.1)),
            ),
            feature_card(
                ids,
                "Workspaces",
                &format!(
                    "Jump to workspaces 1–10 with {}+1..0, or return with {}. Dynamic workspaces keep one empty slot ready.",
                    view.shortcuts.modkey, last_ws.0
                ),
                Some((&ws_arrow_keys.0, ws_arrow_keys.1)),
            ),
            feature_card(
                ids,
                "Status bar & Quick Settings",
                &format!(
                    "The status bar is currently pinned to the {bar_position}. Click the tray or status icons for volume, brightness, Wi-Fi, Night Light, and power."
                ),
                None,
            ),
            feature_card(ids, "Touchpad gestures", &gesture_text, None),
        ]);

    vec![header, live_card, cards]
}

fn page_windows(ids: &mut IdGen, view: &PageView<'_>) -> Vec<Element> {
    let header = page_heading(
        ids,
        "Window management & shortcuts",
        "New windows tile automatically into a master-stack layout. Drag dividers or use your active shortcuts below.",
    );

    let master_pct = view.settings.master_percent.clamp(10, 90);
    let stack_pct = 100 - master_pct;
    let master_frac = f32::from(master_pct) / 100.0;

    let toggle_float = view
        .shortcuts
        .keys_for("toggle-floating", &[])
        .unwrap_or(("Super+V", false));
    let toggle_max = view
        .shortcuts
        .keys_for("toggle-maximize", &[])
        .unwrap_or(("Super+F", false));
    let minimize = view
        .shortcuts
        .keys_for("minimize", &[])
        .unwrap_or(("Super+M", false));

    let diagram = Element::new(ids.next(), Widget::Panel)
        .class("welcome-card")
        .layout(Layout::new().gap(8.0))
        .children(vec![
            Element::heading(ids.next(), "Master-stack layout", HeadingLevel::H3),
            Element::new(ids.next(), Widget::Panel)
                .class("diagram-frame")
                .layout(Layout {
                    flow: Flow::Row,
                    height: Length::Px(96.0),
                    gap: 6.0,
                    ..Default::default()
                })
                .children(vec![
                    Element::new(ids.next(), Widget::Panel)
                        .class("diagram-master")
                        .layout(Layout {
                            width: Length::Percent(master_frac),
                            height: Length::Fill,
                            justify: Justify::Center,
                            align: Align::Center,
                            ..Default::default()
                        })
                        .children(vec![Element::new(
                            ids.next(),
                            Widget::Text(format!("Master ({master_pct}%)")),
                        )]),
                    Element::new(ids.next(), Widget::Panel)
                        .without_surface()
                        .layout(Layout {
                            width: Length::Fill,
                            height: Length::Fill,
                            flow: Flow::Column,
                            gap: 8.0,
                            ..Default::default()
                        })
                        .children(vec![
                            Element::new(ids.next(), Widget::Panel)
                                .class("diagram-tile")
                                .layout(Layout {
                                    width: Length::Fill,
                                    height: Length::Fill,
                                    justify: Justify::Center,
                                    align: Align::Center,
                                    ..Default::default()
                                })
                                .children(vec![Element::new(
                                    ids.next(),
                                    Widget::Text(format!("Stack 1 ({stack_pct}%)")),
                                )]),
                            Element::new(ids.next(), Widget::Panel)
                                .class("diagram-tile")
                                .layout(Layout {
                                    width: Length::Fill,
                                    height: Length::Fill,
                                    justify: Justify::Center,
                                    align: Align::Center,
                                    ..Default::default()
                                })
                                .children(vec![Element::new(
                                    ids.next(),
                                    Widget::Text("Stack 2".into()),
                                )]),
                        ]),
                ]),
            Element::caption(
                ids.next(),
                format!(
                    "Drag the divider between panes to resize. Use {} to float or tile a window, {} to maximize, or {} to minimize to Overview.",
                    toggle_float.0, toggle_max.0, minimize.0
                ),
            )
            .class("muted"),
        ]);

    let practice_card = Element::new(ids.next(), Widget::Panel)
        .class("live-card")
        .layout(Layout::new().gap(8.0))
        .children(vec![
            Element::heading(ids.next(), "Try it live", HeadingLevel::H3),
            live_check_row(
                ids,
                view.live.tried_toggle_floating,
                "Float or tile this welcome window",
                toggle_float.0,
                toggle_float.1,
            ),
        ]);

    let source_caption = if view.shortcuts.from_live_compositor {
        format!(
            "Showing active desktop shortcuts (primary modifier: {}). Custom overrides are tagged.",
            view.shortcuts.modkey
        )
    } else {
        format!(
            "Showing configured shortcuts (primary modifier: {}).",
            view.shortcuts.modkey
        )
    };

    let essential_header = Element::new(ids.next(), Widget::Panel)
        .without_surface()
        .layout(Layout::new().gap(4.0))
        .children(vec![
            Element::heading(ids.next(), "Essential shortcuts", HeadingLevel::H2),
            Element::caption(ids.next(), source_caption).class("muted"),
        ]);

    let mut content = vec![header, diagram, practice_card, essential_header];

    let essential_groups = view.shortcuts.essential_groups();
    for group in &essential_groups {
        content.push(shortcut_group_card(ids, group));
    }

    let all_groups = view.shortcuts.all_groups();
    let all_body = Element::new(SHOW_ALL_BODY, Widget::Panel)
        .without_surface()
        .layout(Layout::new().gap(10.0))
        .children(
            all_groups
                .iter()
                .map(|group| shortcut_group_card(ids, group))
                .collect(),
        );
    let expander = Element::expander(
        SHOW_ALL_EXPANDER,
        SHOW_ALL_DISCLOSURE,
        "Show all shortcuts (including screenshots, media & custom bindings)",
        all_body,
        view.show_all_shortcuts,
    );
    content.push(expander);

    content
}

fn page_customise(ids: &mut IdGen, view: &PageView<'_>) -> Vec<Element> {
    let header = page_heading(
        ids,
        "Optional customisation",
        "Choose your preferred look and primary modifier. Selections save and apply immediately.",
    );

    let mut content = vec![header];

    if let Some(warning) = view.config_warning {
        content.push(
            Element::alert(
                ids.next(),
                format!("Existing settings could not be loaded cleanly: {warning}"),
            )
            .class("status-error"),
        );
    }

    let mode_row = selector_row(
        ids,
        "Theme mode",
        THEME_MODE_BASE,
        &[
            ("System", view.settings.theme_mode == ConfigTheme::System),
            ("Dark", view.settings.theme_mode == ConfigTheme::Dark),
            ("Light", view.settings.theme_mode == ConfigTheme::Light),
        ],
    );
    let contrast_row = selector_row(
        ids,
        "Contrast",
        CONTRAST_BASE,
        &[
            (
                "Standard",
                view.settings.contrast == ContrastPreference::Standard,
            ),
            ("High", view.settings.contrast == ContrastPreference::High),
        ],
    );
    let chroma_row = selector_row(
        ids,
        "Color accent",
        CHROMA_BASE,
        &[
            (
                "Full-color",
                view.settings.chroma == ChromaPreference::FullColor,
            ),
            (
                "Monochrome",
                view.settings.chroma == ChromaPreference::Monochrome,
            ),
        ],
    );

    let appearance_card = Element::new(ids.next(), Widget::Panel)
        .class("welcome-card")
        .layout(Layout::new().gap(8.0))
        .children(vec![
            Element::heading(ids.next(), "Appearance", HeadingLevel::H3),
            mode_row,
            contrast_row,
            chroma_row,
        ]);

    let modkey_row = selector_row(
        ids,
        "Primary modifier (MOD)",
        MODKEY_BASE,
        &[
            ("Super", view.settings.modkey.eq_ignore_ascii_case("Super")),
            ("Alt", view.settings.modkey.eq_ignore_ascii_case("Alt")),
        ],
    );
    let modkey_hint = Element::caption(
        ids.next(),
        format!(
            "Shortcuts using MOD currently expand as {} (for example {}+Q, {}+V, {}+1..0).",
            view.settings.modkey, view.settings.modkey, view.settings.modkey, view.settings.modkey
        ),
    )
    .class("muted");

    let modkey_card = Element::new(ids.next(), Widget::Panel)
        .class("welcome-card")
        .layout(Layout::new().gap(8.0))
        .children(vec![
            Element::heading(ids.next(), "Primary modifier", HeadingLevel::H3),
            modkey_row,
            modkey_hint,
        ]);

    let mut reset_button = Element::action_button(
        BTN_RESET_DEFAULTS,
        "Reset to defaults",
        ButtonVariant::Secondary,
    );
    reset_button.enabled = !view.settings.is_at_welcome_defaults();
    reset_button.tooltip =
        Some("Resets only Theme mode, Contrast, Color accent, and Primary modifier above".into());

    let actions_card = Element::new(ids.next(), Widget::Panel)
        .class("welcome-card")
        .layout(Layout::new().gap(8.0))
        .children(vec![
            Element::caption(
                ids.next(),
                "Reset to defaults restores only the four welcome options above and leaves your other desktop settings untouched. Open Knave Settings for wallpapers, status bar, input devices, window rules, and dock.",
            )
            .class("muted"),
            Element::new(ids.next(), Widget::Panel)
                .without_surface()
                .layout(Layout {
                    flow: Flow::Row,
                    justify: Justify::SpaceBetween,
                    align: Align::Center,
                    gap: 10.0,
                    ..Default::default()
                })
                .children(vec![
                    reset_button,
                    Element::action_button(
                        BTN_OPEN_SETTINGS,
                        "Open Knave Settings",
                        ButtonVariant::Primary,
                    ),
                ]),
        ]);

    content.push(appearance_card);
    content.push(modkey_card);
    content.push(actions_card);

    if let Some(status) = view.status {
        content.push(Element::new(ids.next(), Widget::Text(status.into())).class(
            if view.status_is_error {
                "status-error"
            } else {
                "status-notice"
            },
        ));
    }

    content
}

fn page_help(ids: &mut IdGen, view: &PageView<'_>) -> Vec<Element> {
    let header = page_heading(
        ids,
        "Help & resources",
        "Guides, keyboard references, and community links for getting the most out of Knave.",
    );

    let links_grid = Element::new(ids.next(), Widget::Panel)
        .without_surface()
        .layout(Layout {
            flow: Flow::Grid { columns: 2 },
            gap: 12.0,
            ..Default::default()
        })
        .children(vec![
            resource_card(
                ids,
                LINK_GETTING_STARTED,
                "Getting Started",
                "Walkthrough of desktop concepts, Overview, workspaces, and companion apps.",
                "Open Getting Started guide",
                "https://knave-de.github.io/introduction/getting-started/",
            ),
            resource_card(
                ids,
                LINK_SHORTCUTS,
                "Keyboard Shortcuts",
                "Complete cheat sheet for navigation, window tiling, and media keys.",
                "Open Keyboard Shortcuts",
                "https://knave-de.github.io/desktop/shortcuts/",
            ),
            resource_card(
                ids,
                LINK_CONFIG,
                "Configuration Guide",
                "Reference for desktop appearance, window rules, gestures, and shell styling.",
                "Open Configuration Guide",
                "https://knave-de.github.io/desktop/configuration/",
            ),
            resource_card(
                ids,
                LINK_GITHUB,
                "GitHub & Issues",
                "Browse source code, release notes, or report issues with the desktop.",
                "Open GitHub repository",
                "https://github.com/knave-de/knave/issues",
            ),
        ]);

    let settings_card = Element::new(ids.next(), Widget::Panel)
        .class("welcome-card")
        .layout(Layout {
            flow: Flow::Row,
            justify: Justify::SpaceBetween,
            align: Align::Center,
            gap: 14.0,
            ..Default::default()
        })
        .children(vec![
            Element::new(ids.next(), Widget::Panel)
                .without_surface()
                .layout(Layout::new().gap(4.0))
                .children(vec![
                    Element::heading(ids.next(), "Ready to explore", HeadingLevel::H3),
                    Element::caption(
                        ids.next(),
                        "You can reopen Knave Welcome anytime from Overview by searching for Knave Welcome.",
                    )
                    .class("muted"),
                ]),
            Element::action_button(
                BTN_OPEN_SETTINGS,
                "Open Knave Settings",
                ButtonVariant::Secondary,
            ),
        ]);

    let mut content = vec![header, links_grid, settings_card];
    if let Some(status) = view.status {
        content.push(Element::new(ids.next(), Widget::Text(status.into())).class(
            if view.status_is_error {
                "status-error"
            } else {
                "status-notice"
            },
        ));
    }
    content
}

fn page_heading(ids: &mut IdGen, title: &str, subtitle: &str) -> Element {
    Element::new(ids.next(), Widget::Panel)
        .without_surface()
        .layout(Layout::new().gap(4.0))
        .children(vec![
            Element::heading(ids.next(), title, HeadingLevel::H1),
            Element::new(ids.next(), Widget::Text(subtitle.into())).class("muted"),
        ])
}

fn summary_card(ids: &mut IdGen, title: &str, body: &str) -> Element {
    Element::new(ids.next(), Widget::Panel)
        .class("welcome-card")
        .layout(Layout::new().gap(6.0))
        .children(vec![
            Element::heading(ids.next(), title, HeadingLevel::H3),
            Element::new(ids.next(), Widget::Text(body.into())).class("muted"),
        ])
}

fn feature_card(
    ids: &mut IdGen,
    title: &str,
    description: &str,
    shortcut: Option<(&str, bool)>,
) -> Element {
    let mut children = vec![
        Element::heading(ids.next(), title, HeadingLevel::H3),
        Element::new(ids.next(), Widget::Text(description.into())).class("muted"),
    ];
    if let Some((keys, custom)) = shortcut {
        children.push(key_badges(ids, keys, custom));
    }

    Element::new(ids.next(), Widget::Panel)
        .class("welcome-card")
        .layout(Layout::new().gap(6.0))
        .children(children)
}

fn live_check_row(ids: &mut IdGen, done: bool, label: &str, keys: &str, custom: bool) -> Element {
    let mark = if done { "[Done]" } else { "[Try]" };
    let mark_class = if done { "check-done" } else { "check-pending" };
    Element::new(ids.next(), Widget::Panel)
        .class("shortcut-row")
        .layout(Layout {
            flow: Flow::Row,
            justify: Justify::SpaceBetween,
            align: Align::Center,
            gap: 10.0,
            ..Default::default()
        })
        .children(vec![
            Element::new(ids.next(), Widget::Panel)
                .without_surface()
                .layout(Layout {
                    flow: Flow::Row,
                    align: Align::Center,
                    gap: 8.0,
                    ..Default::default()
                })
                .children(vec![
                    Element::new(ids.next(), Widget::Text(mark.into())).class(mark_class),
                    Element::new(ids.next(), Widget::Text(label.into())),
                ]),
            key_badges(ids, keys, custom),
        ])
}

fn shortcut_group_card(ids: &mut IdGen, group: &ShortcutGroup) -> Element {
    let mut children =
        vec![Element::new(ids.next(), Widget::Text(group.title.into())).class("section-label")];
    for row in &group.rows {
        children.push(shortcut_row_el(ids, row));
    }
    Element::new(ids.next(), Widget::Panel)
        .class("welcome-card")
        .layout(Layout::new().gap(8.0))
        .children(children)
}

fn shortcut_row_el(ids: &mut IdGen, row: &ShortcutRow) -> Element {
    Element::new(ids.next(), Widget::Panel)
        .class("shortcut-row")
        .layout(Layout {
            flow: Flow::Row,
            justify: Justify::SpaceBetween,
            align: Align::Center,
            gap: 10.0,
            ..Default::default()
        })
        .children(vec![
            Element::new(ids.next(), Widget::Text(row.label.clone())),
            key_badges(ids, &row.keys, row.custom),
        ])
}

fn key_badges(ids: &mut IdGen, keys: &str, custom: bool) -> Element {
    let mut children = Vec::new();
    if custom {
        children.push(Element::badge(ids.next(), "Custom").class("custom-pill"));
    }
    children.push(Element::badge(ids.next(), keys).class("kbd-badge"));
    Element::new(ids.next(), Widget::Panel)
        .without_surface()
        .layout(Layout {
            flow: Flow::Row,
            align: Align::Center,
            gap: 6.0,
            ..Default::default()
        })
        .children(children)
}

fn selector_row(ids: &mut IdGen, label: &str, base_id: u64, options: &[(&str, bool)]) -> Element {
    Element::new(ids.next(), Widget::Panel)
        .without_surface()
        .layout(Layout {
            flow: Flow::Row,
            justify: Justify::SpaceBetween,
            align: Align::Center,
            gap: 12.0,
            ..Default::default()
        })
        .children(vec![
            Element::new(ids.next(), Widget::Text(label.into())),
            Element::new(ids.next(), Widget::Panel)
                .without_surface()
                .layout(Layout {
                    flow: Flow::Row,
                    align: Align::Center,
                    gap: 8.0,
                    ..Default::default()
                })
                .children(
                    options
                        .iter()
                        .enumerate()
                        .map(|(index, (option_label, selected))| {
                            Element::new(
                                base_id + index as u64,
                                Widget::Selectable {
                                    label: (*option_label).into(),
                                    selected: *selected,
                                },
                            )
                            .class("option-pill")
                        })
                        .collect(),
                ),
        ])
}

fn resource_card(
    ids: &mut IdGen,
    link_id: u64,
    title: &str,
    summary: &str,
    link_label: &str,
    target: &str,
) -> Element {
    Element::new(ids.next(), Widget::Panel)
        .class("welcome-card")
        .layout(Layout::new().gap(8.0))
        .children(vec![
            Element::heading(ids.next(), title, HeadingLevel::H3),
            Element::new(ids.next(), Widget::Text(summary.into())).class("muted"),
            Element::new(
                link_id,
                Widget::Link {
                    label: link_label.into(),
                    target: target.into(),
                },
            ),
        ])
}

fn describe_gestures(settings: &WelcomeSettings) -> String {
    let mut horizontal = Some(GestureAction::Workspace);
    let mut vertical = Some(GestureAction::Overview);
    for rule in &settings.gestures {
        if rule.fingers == 3 {
            match rule.direction {
                GestureDirection::Horizontal => horizontal = Some(rule.action),
                GestureDirection::Vertical => vertical = Some(rule.action),
            }
        }
    }
    let describe_action = |action: Option<GestureAction>, dir: &str| match action {
        Some(GestureAction::Workspace) => format!("3-finger {dir} swipe switches workspaces"),
        Some(GestureAction::Overview) => format!("3-finger {dir} swipe opens Overview"),
        Some(GestureAction::None) | None => format!("3-finger {dir} swipe passes to apps"),
    };
    format!(
        "{}; {}.",
        describe_action(horizontal, "horizontal"),
        describe_action(vertical, "vertical")
    )
}
