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
pub const BTN_STAR_GITHUB: u64 = 342;

pub const LINK_GETTING_STARTED: u64 = 400;
pub const LINK_SHORTCUTS: u64 = 401;
pub const LINK_CONFIG: u64 = 402;
pub const LINK_GITHUB: u64 = 403;

pub const GITHUB_REPO_URL: &str = "https://github.com/knave-de/knave";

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
    padding: 6px 16px;
}
.step-pill {
    text-align: center;
    padding: 3px 4px;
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
    padding: 8px 16px;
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
.centered { text-align: center; }
.check-done { color: var(--success); font-weight: 600; }
.shortcut-row {
    background-color: var(--surface);
    border-radius: 8px;
    padding: 5px 12px;
}
.diagram-frame {
    background-color: var(--surface-sunken);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 10px;
}
.divider { background-color: var(--border-strong); border-radius: 4px; }
.pane {
 text-align: center;
 border: 1px solid var(--border-strong);
 border-radius: 8px;
 background-color: var(--surface-raised);
 padding: 2px;
}
.pane:selected {
 background-color: var(--surface-selected);
 border: 2px solid var(--accent);
}
.option-pill {
    text-align: center;
    padding: 2px 10px;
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
.github-star-btn {
    background-color: var(--surface-raised);
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    padding: 0px;
}
.github-star-btn:hover {
    background-color: var(--surface-hover);
    border: 1px solid #e3b341;
}
.github-star-btn-starred {
    background-color: var(--surface-selected);
    border: 1px solid #e3b341;
    border-radius: 8px;
    padding: 0px;
}
.github-star-main {
    padding: 7px 12px;
}
.github-star-cap {
    border-left: 1px solid var(--border-strong);
    padding: 7px 11px;
}
.github-star-label {
    font-size: 13px;
    font-weight: 600;
}
.github-pill {
    background-color: var(--surface-sunken);
    border: 1px solid var(--border);
    border-radius: 999px;
    padding: 1px 7px;
    font-size: 11px;
    font-weight: 600;
    color: var(--text-secondary);
}
.github-pill-starred {
    background-color: var(--surface-sunken);
    border: 1px solid #e3b341;
    border-radius: 999px;
    padding: 1px 7px;
    font-size: 11px;
    font-weight: 600;
    color: #e3b341;
}
";

pub struct PageView<'a> {
    pub page: usize,
    pub demo: &'a Playground,
    pub light_theme: bool,
    pub starred_github: bool,
    pub settings: &'a WelcomeSettings,
    pub shortcuts: &'a ShortcutsCatalog,
    pub live: &'a LiveChecklist,
    pub show_all_shortcuts: bool,
    pub status: Option<&'a str>,
    pub status_is_error: bool,
    pub config_warning: Option<&'a str>,
    pub logo_dark: Option<&'a UiImage>,
    pub logo_light: Option<&'a UiImage>,
    pub github_dark: Option<&'a UiImage>,
    pub github_light: Option<&'a UiImage>,
    pub star_outline: Option<&'a UiImage>,
    pub star_filled: Option<&'a UiImage>,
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
    hero_children
        .push(Element::heading(ids.next(), "Welcome to Knave", HeadingLevel::H1).class("centered"));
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

    let shortcuts = grid(
        ids,
        2,
        [
            "Explore the desktop",
            "Try window tiling",
            "Choose your style",
            "Find help",
        ]
        .into_iter()
        .enumerate()
        .map(|(i, label)| {
            Element::action_button(JUMP + i as u64, label, ButtonVariant::Secondary)
                .layout(Layout::new().height(Length::Px(48.)))
        })
        .collect(),
    );
    let star_button = github_star_button(ids, view);
    let mut content = vec![hero, shortcuts, star_button];
    if let Some(status) = view.status {
        content.push(
            Element::new(ids.next(), Widget::Text(status.into()))
                .class(if view.status_is_error {
                    "status-error"
                } else {
                    "status-notice"
                })
                .class("centered"),
        );
    }
    content
}

pub const JUMP: u64 = 30;

fn grid(ids: &mut IdGen, columns: usize, children: Vec<Element>) -> Element {
    Element::new(ids.next(), Widget::Panel)
        .without_surface()
        .layout(Layout {
            flow: Flow::Grid { columns },
            gap: 8.,
            ..Default::default()
        })
        .children(children)
}

fn heading(ids: &mut IdGen, title: &str) -> Element {
    Element::heading(ids.next(), title, HeadingLevel::H1)
}

fn page_navigation(ids: &mut IdGen, view: &PageView<'_>) -> Vec<Element> {
    let title = heading(ids, "Desktop navigation");
    let mut checks = vec![Element::heading(
        ids.next(),
        if view.live.connected {
            "Try it live"
        } else {
            "Desktop shortcuts"
        },
        HeadingLevel::H3,
    )];
    let mut explained_super = false;
    for (label, done, dispatches) in [
        (
            "Open Overview",
            view.live.tried_overview,
            &["toggle-overview"][..],
        ),
        (
            "Switch workspace",
            view.live.tried_workspace_switch,
            &["previous-workspace", "next-workspace"][..],
        ),
    ] {
        let bindings: Vec<_> = dispatches
            .iter()
            .filter_map(|d| view.shortcuts.keys_for(d, &[]))
            .collect();
        let keys = bindings.iter().map(|b| b.0).collect::<Vec<_>>().join(" / ");
        let display_keys = if keys.is_empty() {
            "Unbound".to_string()
        } else {
            annotate_first_super(&keys, &mut explained_super)
        };
        let mut row = vec![];
        if view.live.connected {
            row.push(
                Element::badge(ids.next(), if done { "Done" } else { "Try" })
                    .class(if done { "check-done" } else { "version-badge" })
                    .layout(Layout::new().width(Length::Px(66.))),
            );
        }
        row.push(Element::new(ids.next(), Widget::Text(label.into())));
        row.push(key_badges(ids, &display_keys, bindings.iter().any(|b| b.1)));
        checks.push(
            Element::new(ids.next(), Widget::Panel)
                .class("shortcut-row")
                .layout(Layout {
                    flow: Flow::Row,
                    align: Align::Center,
                    gap: 12.,
                    ..Default::default()
                })
                .children(row),
        );
    }
    let live = Element::new(ids.next(), Widget::Panel)
        .class("live-card")
        .children(checks);
    let bar = match view.settings.bar_position {
        BarPosition::Top => "Top bar",
        BarPosition::Bottom => "Bottom bar",
    };
    let gestures = describe_gestures(view.settings);
    let cards = [
        ("Overview", "Click a dock icon to launch an app."),
        ("Workspaces", "Drag windows between previews."),
        (bar, "Click status icons for Quick Settings."),
        ("Three-finger swipes", gestures.as_str()),
    ]
    .into_iter()
    .map(|(label, hint)| {
        Element::new(ids.next(), Widget::Panel)
            .class("welcome-card")
            .layout(Layout::new().gap(3.))
            .children(vec![
                Element::heading(ids.next(), label, HeadingLevel::H3),
                Element::new(ids.next(), Widget::Text(hint.into())).class("muted"),
            ])
    })
    .collect();
    vec![title, live, grid(ids, 2, cards)]
}

pub const DIVIDER: u64 = 50;
const PANE: u64 = 51;
const SWAP: u64 = 54;
const FLOAT: u64 = 55;
const MAXIMIZE: u64 = 56;
const COUNT: u64 = 57;

#[derive(Debug)]
pub struct Playground {
    pub split: f64,
    order: [usize; 3],
    selected: usize,
    floating: bool,
    maximized: bool,
    count: usize,
}
impl Playground {
    pub fn new(percent: u8) -> Self {
        Self {
            split: f64::from(percent) / 100.,
            order: [0, 1, 2],
            selected: 0,
            floating: false,
            maximized: false,
            count: 3,
        }
    }
    pub fn activate(&mut self, id: u64) -> bool {
        match id {
            PANE..SWAP if !self.floating && !self.maximized => self.selected = (id - PANE) as usize,
            SWAP if !self.floating && !self.maximized => {
                let index = self.order.iter().position(|&w| w == self.selected).unwrap();
                self.order.swap(0, index.max(1));
            }
            FLOAT if !self.maximized => self.floating = !self.floating,
            MAXIMIZE => self.maximized = !self.maximized,
            COUNT if !self.maximized && !self.floating => {
                self.count = 5 - self.count;
                if !self.order[..self.count].contains(&self.selected) {
                    self.selected = self.order[0];
                }
            }
            _ => return false,
        }
        true
    }
    fn pane(&self, id: usize, role: &str) -> Element {
        let name = ["Notes", "Files", "Web"][id];
        let mut pane = Element::new(
            PANE + id as u64,
            Widget::Selectable {
                label: format!("{name} · {role}"),
                selected: id == self.selected,
            },
        )
        .class("pane")
        .layout(Layout::new().height(Length::Fill));
        pane.enabled = !self.floating || self.selected == id;
        pane
    }
    fn workspace(&self, ids: &mut IdGen) -> Element {
        let mut layers = vec![];
        if self.maximized {
            layers.push(self.pane(self.selected, "Maximized"));
        } else {
            let tiled: Vec<_> = self.order[..self.count]
                .iter()
                .copied()
                .filter(|&id| !self.floating || id != self.selected)
                .collect();
            let master = self.pane(tiled[0], "Master");
            if tiled.len() > 1 {
                let stack = Element::new(ids.next(), Widget::Panel)
                    .without_surface()
                    .layout(Layout::new().height(Length::Fill).gap(6.))
                    .children(
                        tiled[1..]
                            .iter()
                            .map(|&id| self.pane(id, "Stack"))
                            .collect(),
                    );
                let mut split = Element::split_view(
                    ids.next(),
                    DIVIDER,
                    master,
                    stack,
                    Orientation::Horizontal,
                    self.split,
                    160.,
                )
                .expect("finite playground split");
                split.layout.height = Length::Fill;
                split.children[1].classes.push("divider".into());
                layers.push(split);
            } else {
                layers.push(master);
            }
            if self.floating {
                layers.push(self.pane(self.selected, "Floating").layout(Layout {
                    width: Length::Px(204.),
                    height: Length::Px(44.),
                    offset: [0., 38.],
                    ..Default::default()
                }));
            }
        }
        Element::new(ids.next(), Widget::Panel)
            .class("diagram-frame")
            .layout(Layout {
                flow: Flow::Overlay,
                align: Align::Center,
                height: Length::Px(148.),
                ..Default::default()
            })
            .children(layers)
    }
}

fn page_windows(ids: &mut IdGen, view: &PageView<'_>) -> Vec<Element> {
    let d = view.demo;
    let normal = !d.floating && !d.maximized;
    let actions = [
        (SWAP, "Swap", normal),
        (
            FLOAT,
            if d.floating { "Tile" } else { "Float" },
            !d.maximized,
        ),
        (
            MAXIMIZE,
            if d.maximized { "Restore" } else { "Maximize" },
            true,
        ),
        (
            COUNT,
            if d.count == 3 {
                "Remove last"
            } else {
                "Add window"
            },
            normal,
        ),
    ]
    .into_iter()
    .map(|(id, label, enabled)| {
        let mut button = Element::action_button(id, label, ButtonVariant::Secondary);
        button.enabled = enabled;
        button
    })
    .collect();
    let hint = if d.maximized {
        "Restore to return to the previous layout."
    } else if d.floating {
        "Tile the floating window to put it back in the layout."
    } else {
        "Click a window to select it. Drag the divider to resize."
    };
    let mut content = vec![
        heading(ids, "Window playground"),
        d.workspace(ids),
        grid(ids, 4, actions),
        Element::new(ids.next(), Widget::Text(hint.into())).class("muted"),
        Element::new(
            ids.next(),
            Widget::Text(
                "Desktop titlebars: drag to move, or click to minimize, maximize or close.".into(),
            ),
        )
        .class("muted"),
    ];
    let groups = if view.show_all_shortcuts {
        view.shortcuts
            .all_groups()
            .iter()
            .map(|g| shortcut_group_card(ids, g))
            .collect()
    } else {
        vec![]
    };
    let body = Element::new(SHOW_ALL_BODY, Widget::Panel)
        .without_surface()
        .children(groups);
    content.push(Element::expander(
        SHOW_ALL_EXPANDER,
        SHOW_ALL_DISCLOSURE,
        if view.shortcuts.from_live_compositor {
            "Keyboard shortcuts · Live"
        } else {
            "Keyboard shortcuts"
        },
        body,
        view.show_all_shortcuts,
    ));
    content
}

fn page_customise(ids: &mut IdGen, view: &PageView<'_>) -> Vec<Element> {
    let header = heading(ids, "Customise");
    let mut content = vec![header];

    if view.config_warning.is_some() {
        content.push(
            Element::alert(ids.next(), "Could not load your settings.").class("status-error"),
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

    let modkey_row = selector_row(
        ids,
        "Primary modifier",
        MODKEY_BASE,
        &[
            ("Super", view.settings.modkey.eq_ignore_ascii_case("Super")),
            ("Alt", view.settings.modkey.eq_ignore_ascii_case("Alt")),
        ],
    );
    content.push(
        Element::new(ids.next(), Widget::Panel)
            .class("welcome-card")
            .children(vec![mode_row, contrast_row, chroma_row, modkey_row]),
    );
    let mut reset_button = Element::action_button(
        BTN_RESET_DEFAULTS,
        "Reset to defaults",
        ButtonVariant::Secondary,
    );
    reset_button.enabled = !view.settings.is_at_welcome_defaults();
    reset_button.tooltip =
        Some("Resets only Theme mode, Contrast, Color accent, and Primary modifier above".into());

    content.push(grid(
        ids,
        2,
        vec![
            reset_button,
            Element::action_button(
                BTN_OPEN_SETTINGS,
                "Open Knave Settings",
                ButtonVariant::Primary,
            ),
        ],
    ));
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
    let cards = [
        (
            LINK_GETTING_STARTED,
            "Getting Started",
            "https://knave-de.github.io/introduction/getting-started/",
        ),
        (
            LINK_SHORTCUTS,
            "Keyboard Shortcuts",
            "https://knave-de.github.io/desktop/shortcuts/",
        ),
        (
            LINK_CONFIG,
            "Configuration Guide",
            "https://knave-de.github.io/desktop/configuration/",
        ),
        (
            LINK_GITHUB,
            "GitHub Issues",
            "https://github.com/knave-de/knave/issues",
        ),
    ]
    .into_iter()
    .map(|(id, label, target)| {
        Element::new(ids.next(), Widget::Panel)
            .class("welcome-card")
            .layout(Layout {
                height: Length::Px(76.),
                justify: Justify::Center,
                align: Align::Center,
                ..Default::default()
            })
            .children(vec![
                Element::new(
                    id,
                    Widget::Link {
                        label: label.into(),
                        target: target.into(),
                    },
                )
                .layout(Layout::new().width(Length::Auto)),
            ])
    })
    .collect();
    let mut content = vec![
        heading(ids, "Help & resources"),
        grid(ids, 2, cards),
        Element::action_button(
            BTN_OPEN_SETTINGS,
            "Open Knave Settings",
            ButtonVariant::Secondary,
        ),
        github_star_button(ids, view),
    ];
    if let Some(status) = view.status {
        content.push(
            Element::new(ids.next(), Widget::Text(status.into()))
                .class(if view.status_is_error {
                    "status-error"
                } else {
                    "status-notice"
                })
                .class("centered"),
        );
    }
    content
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

fn github_star_button(ids: &mut IdGen, view: &PageView<'_>) -> Element {
    let star_img = if view.starred_github {
        view.star_filled.cloned()
    } else {
        view.star_outline.cloned()
    }
    .or_else(|| assets::star_icon(view.starred_github));

    let github_img = if view.light_theme {
        view.github_light.or(view.github_dark).cloned()
    } else {
        view.github_dark.or(view.github_light).cloned()
    }
    .or_else(|| assets::github_icon(view.light_theme));

    let image_style = ImageStyle {
        fit: ImageFit::Contain,
        opacity: 1.0,
        corner_radius: 0.0,
    };

    let mut main_children = Vec::new();
    if let Some(star) = star_img {
        main_children.push(
            Element::new(ids.next(), Widget::Image(star, image_style)).layout(
                Layout::new()
                    .width(Length::Px(16.0))
                    .height(Length::Px(16.0)),
            ),
        );
    }
    main_children.push(
        Element::new(
            ids.next(),
            Widget::Text(
                if view.starred_github {
                    "Starred!"
                } else {
                    "Star on GitHub"
                }
                .into(),
            ),
        )
        .class("github-star-label")
        .layout(Layout::new().width(Length::Auto)),
    );
    main_children.push(
        Element::badge(
            ids.next(),
            if view.starred_github { "Thanks!" } else { "+1" },
        )
        .class(if view.starred_github {
            "github-pill-starred"
        } else {
            "github-pill"
        })
        .layout(Layout::new().width(Length::Auto)),
    );

    let main_part = Element::new(ids.next(), Widget::Panel)
        .without_surface()
        .class("github-star-main")
        .layout(Layout {
            flow: Flow::Row,
            width: Length::Auto,
            height: Length::Auto,
            align: Align::Center,
            gap: 7.0,
            ..Default::default()
        })
        .children(main_children);

    let mut cap_children = Vec::new();
    if let Some(gh) = github_img {
        cap_children.push(
            Element::new(ids.next(), Widget::Image(gh, image_style)).layout(
                Layout::new()
                    .width(Length::Px(16.0))
                    .height(Length::Px(16.0)),
            ),
        );
    }
    let cap_part = Element::new(ids.next(), Widget::Panel)
        .class("github-star-cap")
        .layout(Layout {
            flow: Flow::Row,
            width: Length::Auto,
            height: Length::Auto,
            align: Align::Center,
            justify: Justify::Center,
            ..Default::default()
        })
        .children(cap_children);

    let mut button = Element::action_button(BTN_STAR_GITHUB, "", ButtonVariant::Secondary)
        .class(if view.starred_github {
            "github-star-btn-starred"
        } else {
            "github-star-btn"
        })
        .layout(Layout {
            flow: Flow::Row,
            width: Length::Auto,
            height: Length::Auto,
            align: Align::Center,
            gap: 0.0,
            ..Default::default()
        })
        .children(vec![main_part, cap_part]);
    button.semantics.name = Some("Star Knave on GitHub".into());
    button.tooltip = Some("Star knave-de/knave on GitHub".into());

    Element::new(ids.next(), Widget::Panel)
        .without_surface()
        .layout(Layout {
            flow: Flow::Row,
            justify: Justify::Center,
            align: Align::Center,
            ..Default::default()
        })
        .children(vec![button])
}

fn annotate_first_super(keys: &str, explained: &mut bool) -> String {
    if *explained {
        return keys.to_string();
    }
    for (start, _) in keys.match_indices("Super") {
        let left_ok = keys[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_ascii_alphanumeric());
        let end = start + "Super".len();
        let right_ok = keys[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_ascii_alphanumeric());
        if left_ok && right_ok {
            *explained = true;
            return format!("{}Super (Windows key){}", &keys[..start], &keys[end..]);
        }
    }
    keys.to_string()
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
            width: Length::Auto,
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
                    width: Length::Px(378.),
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
    let action = |a| match a {
        Some(GestureAction::Workspace) => "workspaces",
        Some(GestureAction::Overview) => "Overview",
        _ => "apps",
    };
    format!(
        "Across: {} · Up/down: {}",
        action(horizontal),
        action(vertical)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playground_preserves_selection_and_split_across_layout_changes() {
        let mut demo = Playground::new(62);
        assert!(demo.activate(PANE + 2));
        assert!(demo.activate(SWAP));
        assert_eq!(demo.order, [2, 1, 0]);
        assert!(demo.activate(FLOAT));
        assert!(demo.activate(MAXIMIZE));
        assert!(!demo.activate(COUNT));
        assert!(demo.activate(MAXIMIZE));
        assert!(demo.floating);
        assert!(demo.activate(FLOAT));
        assert!(demo.activate(PANE));
        assert!(demo.activate(COUNT));
        assert_eq!(demo.selected, 2);
        assert_eq!(demo.count, 2);
        assert!(demo.activate(COUNT));
        assert_eq!(demo.count, 3);
        assert_eq!(demo.split, 0.62);
    }

    fn collect_texts(element: &Element, out: &mut Vec<String>) {
        if let Widget::Text(text) = &element.widget
            && !text.is_empty()
        {
            out.push(text.clone());
        }
        for child in &element.children {
            collect_texts(child, out);
        }
    }

    #[test]
    fn annotate_first_super_only_annotates_first_occurrence_and_page_navigation_uses_it() {
        let mut explained = false;
        assert_eq!(annotate_first_super("Alt", &mut explained), "Alt");
        assert!(!explained);

        assert_eq!(annotate_first_super("SuperKey", &mut explained), "SuperKey");
        assert!(!explained);

        assert_eq!(
            annotate_first_super("Super", &mut explained),
            "Super (Windows key)"
        );
        assert!(explained);
        assert_eq!(
            annotate_first_super("Super+Left / Super+Right", &mut explained),
            "Super+Left / Super+Right"
        );

        let mut explained_compound = false;
        assert_eq!(
            annotate_first_super("Super+Left / Super+Right", &mut explained_compound),
            "Super (Windows key)+Left / Super+Right"
        );
        assert!(explained_compound);

        let cfg = knave_config::Config::default();
        let settings = WelcomeSettings::from_config(&cfg);
        let shortcuts = ShortcutsCatalog::from_config(&cfg);
        let demo = Playground::new(settings.master_percent);
        let live = LiveChecklist::default();
        let view = PageView {
            page: 1,
            demo: &demo,
            light_theme: false,
            starred_github: false,
            settings: &settings,
            shortcuts: &shortcuts,
            live: &live,
            show_all_shortcuts: false,
            status: None,
            status_is_error: false,
            config_warning: None,
            logo_dark: None,
            logo_light: None,
            github_dark: None,
            github_light: None,
            star_outline: None,
            star_filled: None,
        };
        let root = build_scene_root(&view);
        let mut texts = Vec::new();
        collect_texts(&root, &mut texts);
        assert!(texts.iter().any(|t| t == "Super (Windows key)"));
        assert!(texts.iter().any(|t| t == "Super+Left / Super+Right"));
    }

    fn find_element(element: &Element, id: u64) -> Option<&Element> {
        if element.id.0 == id {
            return Some(element);
        }
        element
            .children
            .iter()
            .find_map(|child| find_element(child, id))
    }

    fn count_images(element: &Element) -> usize {
        let self_count = usize::from(matches!(element.widget, Widget::Image(..)));
        self_count + element.children.iter().map(count_images).sum::<usize>()
    }

    #[test]
    fn first_and_last_pages_expose_star_on_github() {
        let cfg = knave_config::Config::default();
        let settings = WelcomeSettings::from_config(&cfg);
        let shortcuts = ShortcutsCatalog::from_config(&cfg);
        let demo = Playground::new(settings.master_percent);
        let live = LiveChecklist::default();

        let base_view = PageView {
            page: 0,
            demo: &demo,
            light_theme: false,
            starred_github: false,
            settings: &settings,
            shortcuts: &shortcuts,
            live: &live,
            show_all_shortcuts: false,
            status: None,
            status_is_error: false,
            config_warning: None,
            logo_dark: None,
            logo_light: None,
            github_dark: None,
            github_light: None,
            star_outline: None,
            star_filled: None,
        };

        for page in [0, 4] {
            let root = build_scene_root(&PageView { page, ..base_view });
            let btn = find_element(&root, BTN_STAR_GITHUB)
                .expect("page should include Star on GitHub split button");
            let mut texts = Vec::new();
            collect_texts(btn, &mut texts);
            assert!(texts.iter().any(|t| t == "Star on GitHub"));
            assert!(texts.iter().any(|t| t == "+1"));
            assert_eq!(count_images(btn), 2);

            let starred_root = build_scene_root(&PageView {
                page,
                starred_github: true,
                ..base_view
            });
            let starred_btn = find_element(&starred_root, BTN_STAR_GITHUB)
                .expect("starred page should include Star on GitHub split button");
            let mut starred_texts = Vec::new();
            collect_texts(starred_btn, &mut starred_texts);
            assert!(starred_texts.iter().any(|t| t == "Starred!"));
            assert!(starred_texts.iter().any(|t| t == "Thanks!"));
            assert_eq!(count_images(starred_btn), 2);
        }
    }
}
