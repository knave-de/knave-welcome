use std::{
    path::PathBuf,
    process::{Command, Stdio},
};

use knave_app::{AppContext, AppResult, Application, KeyEvent};
use knave_config::{ChromaPreference, Config, ContrastPreference, Theme as ConfigTheme};
use knave_ui::{
    UiImage,
    toolkit::{Action, ElementId, Key, Scene, TextMeasurer, Theme, ThemePolicy},
};

use crate::{
    assets,
    config::{self, ConfigStore, WelcomeSettings},
    live::{LiveChecklist, LiveWatcher},
    pages::{
        self, BTN_BACK, BTN_NEXT_FINISH, BTN_OPEN_SETTINGS, BTN_RESET_DEFAULTS, BTN_STAR_GITHUB,
        CHROMA_BASE, CONTRAST_BASE, GITHUB_REPO_URL, MODKEY_BASE, PageView, SHOW_ALL_DISCLOSURE,
        STEP_BASE, STEP_COUNT, STYLESHEET, THEME_MODE_BASE,
    },
    shortcuts::ShortcutsCatalog,
    state, theme,
};

const APP_ID: &str = "de.knave.Welcome";

pub struct WelcomeApp {
    scene: Scene,
    page: usize,
    demo: pages::Playground,
    first_login: bool,
    seen_marker: Option<PathBuf>,
    store: ConfigStore,
    sync_desktop: bool,
    desktop_config: Config,
    settings: WelcomeSettings,
    shortcuts: ShortcutsCatalog,
    live: LiveChecklist,
    watcher: Option<LiveWatcher>,
    show_all_shortcuts: bool,
    light_theme: bool,
    starred_github: bool,
    status: Option<String>,
    status_is_error: bool,
    config_warning: Option<String>,
    logo_dark: Option<UiImage>,
    logo_light: Option<UiImage>,
    github_dark: Option<UiImage>,
    github_light: Option<UiImage>,
    star_outline: Option<UiImage>,
    star_filled: Option<UiImage>,
}

impl WelcomeApp {
    pub fn new(
        first_login: bool,
        seen_marker: Option<PathBuf>,
        store: ConfigStore,
        sync_desktop: bool,
    ) -> AppResult<Self> {
        let (desktop_config, settings, config_warning) = store.load_or_default();
        let shortcuts = if sync_desktop {
            ShortcutsCatalog::load(&desktop_config)
        } else {
            ShortcutsCatalog::from_config(&desktop_config)
        };
        let light_theme = desktop_config.appearance.effective_theme().is_light();
        let logo_dark = assets::logo_image(false);
        let logo_light = assets::logo_image(true);
        let github_dark = assets::github_icon(false);
        let github_light = assets::github_icon(true);
        let star_outline = assets::star_icon(false);
        let star_filled = assets::star_icon(true);

        let demo = pages::Playground::new(settings.master_percent);
        let view = PageView {
            page: 0,
            demo: &demo,
            light_theme,
            starred_github: false,
            settings: &settings,
            shortcuts: &shortcuts,
            live: &LiveChecklist::default(),
            show_all_shortcuts: false,
            status: None,
            status_is_error: false,
            config_warning: config_warning.as_deref(),
            logo_dark: logo_dark.as_ref(),
            logo_light: logo_light.as_ref(),
            github_dark: github_dark.as_ref(),
            github_light: github_light.as_ref(),
            star_outline: star_outline.as_ref(),
            star_filled: star_filled.as_ref(),
        };

        let mut scene = Scene::new(pages::build_scene_root(&view))?;
        scene.set_stylesheet(STYLESHEET)?;

        Ok(Self {
            scene,
            demo,
            page: 0,
            first_login,
            seen_marker,
            store,
            sync_desktop,
            desktop_config,
            settings,
            shortcuts,
            live: LiveChecklist::default(),
            watcher: None,
            show_all_shortcuts: false,
            light_theme,
            starred_github: false,
            status: None,
            status_is_error: false,
            config_warning,
            logo_dark,
            logo_light,
            github_dark,
            github_light,
            star_outline,
            star_filled,
        })
    }

    fn render(&mut self) -> AppResult {
        let view = PageView {
            page: self.page,
            demo: &self.demo,
            light_theme: self.light_theme,
            starred_github: self.starred_github,
            settings: &self.settings,
            shortcuts: &self.shortcuts,
            live: &self.live,
            show_all_shortcuts: self.show_all_shortcuts,
            status: self.status.as_deref(),
            status_is_error: self.status_is_error,
            config_warning: self.config_warning.as_deref(),
            logo_dark: self.logo_dark.as_ref(),
            logo_light: self.logo_light.as_ref(),
            github_dark: self.github_dark.as_ref(),
            github_light: self.github_light.as_ref(),
            star_outline: self.star_outline.as_ref(),
            star_filled: self.star_filled.as_ref(),
        };
        self.scene.replace(pages::build_scene_root(&view))?;
        Ok(())
    }

    fn record_seen_if_needed(&self) {
        if self.first_login
            && let Some(path) = &self.seen_marker
            && let Err(error) = state::mark_seen(path)
        {
            eprintln!("knave-welcome: could not record welcome state: {error}");
        }
    }

    fn close_window(&mut self, ctx: &mut AppContext<'_>) {
        self.record_seen_if_needed();
        if let Some(mut watcher) = self.watcher.take() {
            watcher.stop();
        }
        ctx.close();
    }

    fn refresh_shortcuts(&mut self) {
        self.shortcuts = if self.sync_desktop {
            ShortcutsCatalog::load(&self.desktop_config)
        } else {
            ShortcutsCatalog::from_config(&self.desktop_config)
        };
    }

    fn set_page(&mut self, next: usize) -> AppResult {
        let clamped = next.min(STEP_COUNT - 1);
        if clamped != self.page {
            self.page = clamped;
            self.status = None;
            self.status_is_error = false;
            if matches!(self.page, 1 | 2) && self.sync_desktop {
                self.refresh_shortcuts();
            }
            self.render()?;
        }
        Ok(())
    }

    fn apply_saved_config(&mut self, next_config: Config, notice: &str) -> AppResult {
        self.desktop_config = next_config;
        self.settings = WelcomeSettings::from_config(&self.desktop_config);
        self.config_warning = None;
        self.light_theme = self.desktop_config.appearance.effective_theme().is_light();
        if let Ok(selection) = theme::selection_for_config(&self.desktop_config) {
            let _ = self.scene.set_theme_policy_stylesheets(
                selection.policy,
                "",
                &selection.stylesheet,
            );
        }
        let reload_notice = if self.sync_desktop {
            config::trigger_reload()
        } else {
            None
        };
        self.refresh_shortcuts();
        if let Some(warning) = reload_notice {
            eprintln!("knave-welcome: {warning}");
            self.status = Some("Saved settings. Desktop reload failed.".into());
            self.status_is_error = true;
        } else {
            self.status = Some(notice.into());
            self.status_is_error = false;
        }
        self.render()
    }

    fn save_updated_settings(&mut self, candidate: WelcomeSettings, notice: &str) -> AppResult {
        match self.store.save_welcome_settings(&candidate) {
            Ok(updated) => self.apply_saved_config(updated, notice),
            Err(error) => {
                eprintln!("knave-welcome: {error}");
                self.status = Some("Could not save your settings.".into());
                self.status_is_error = true;
                self.render()
            }
        }
    }

    fn reset_welcome_defaults(&mut self) -> AppResult {
        match self.store.reset_welcome_defaults() {
            Ok(updated) => self.apply_saved_config(updated, "Welcome settings reset to defaults."),
            Err(error) => {
                eprintln!("knave-welcome: {error}");
                self.status = Some("Could not save your settings.".into());
                self.status_is_error = true;
                self.render()
            }
        }
    }

    fn open_settings_app(&mut self) -> AppResult {
        match Command::new("knave-settings")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(_child) => {
                self.status = Some("Opened Knave Settings.".into());
                self.status_is_error = false;
            }
            Err(_) => {
                self.status =
                    Some("Knave Settings is not installed or could not be found on PATH.".into());
                self.status_is_error = true;
            }
        }
        self.render()
    }

    fn open_external_link(&mut self, target: &str, ctx: &mut AppContext<'_>) -> AppResult {
        let opened = Command::new("xdg-open")
            .arg(target)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .is_ok();
        if opened {
            self.status = Some(format!("Opened {target} in your browser."));
            self.status_is_error = false;
        } else if ctx.clipboard_store(target.to_string()).is_ok() {
            self.status = Some(format!(
                "Could not launch a browser — copied {target} to the clipboard."
            ));
            self.status_is_error = true;
        } else {
            self.status = Some(format!("Could not launch a browser. Visit: {target}"));
            self.status_is_error = true;
        }
        self.render()
    }

    pub fn is_light_theme(&self) -> bool {
        self.light_theme
    }
}

impl Application for WelcomeApp {
    fn app_id(&self) -> Option<&str> {
        Some(APP_ID)
    }

    fn ready(&mut self, _text: &mut dyn TextMeasurer, ctx: &mut AppContext<'_>) -> AppResult {
        if self.sync_desktop
            && self.watcher.is_none()
            && let Some(wake) = ctx.wake_handle()
        {
            self.watcher = LiveWatcher::start(wake, std::process::id(), APP_ID);
        }
        self.render()
    }

    fn theme_policy_changed(&mut self, policy: ThemePolicy) -> AppResult {
        self.light_theme = policy.scheme == Theme::Light;
        Ok(())
    }

    fn refresh_theme(
        &mut self,
        _text: &mut dyn TextMeasurer,
        ctx: &mut AppContext<'_>,
    ) -> AppResult {
        self.render()?;
        ctx.request_redraw();
        Ok(())
    }

    fn wake(&mut self, _text: &mut dyn TextMeasurer, ctx: &mut AppContext<'_>) -> AppResult {
        if let Some(watcher) = &self.watcher {
            let latest = watcher.snapshot();
            if latest != self.live {
                self.live = latest;
                self.render()?;
                ctx.request_redraw();
            }
        }
        Ok(())
    }

    fn scene(&mut self) -> &mut Scene {
        &mut self.scene
    }

    fn key_event(&mut self, event: &KeyEvent, ctx: &mut AppContext<'_>) -> AppResult<bool> {
        if !event.pressed || event.repeat || !event.modifiers.is_empty() {
            return Ok(false);
        }
        match event.key {
            Key::Right => {
                if self.page + 1 < STEP_COUNT {
                    self.set_page(self.page + 1)?;
                    ctx.request_redraw();
                }
                Ok(true)
            }
            Key::Left => {
                if self.page > 0 {
                    self.set_page(self.page - 1)?;
                    ctx.request_redraw();
                }
                Ok(true)
            }
            Key::Escape => {
                self.close_window(ctx);
                Ok(true)
            }
            Key::Character(c @ '1'..='5') => {
                let target = (c as usize) - ('1' as usize);
                self.set_page(target)?;
                ctx.request_redraw();
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn close_requested(&mut self, _ctx: &mut AppContext<'_>) -> AppResult<bool> {
        self.record_seen_if_needed();
        if let Some(mut watcher) = self.watcher.take() {
            watcher.stop();
        }
        Ok(true)
    }

    fn action(&mut self, action: Action, ctx: &mut AppContext<'_>) -> AppResult {
        match action {
            Action::Activated(ElementId(id))
                if (STEP_BASE..STEP_BASE + STEP_COUNT as u64).contains(&id) =>
            {
                self.set_page((id - STEP_BASE) as usize)?;
            }
            Action::Activated(ElementId(id)) if (pages::JUMP..pages::JUMP + 4).contains(&id) => {
                self.set_page((id - pages::JUMP + 1) as usize)?
            }
            Action::Activated(ElementId(id)) if self.page == 2 && self.demo.activate(id) => {
                self.render()?
            }
            Action::ValueChanged(ElementId(pages::DIVIDER), value) => self.demo.split = value,
            Action::Activated(ElementId(BTN_BACK)) => {
                if self.page > 0 {
                    self.set_page(self.page - 1)?;
                }
            }
            Action::Activated(ElementId(BTN_NEXT_FINISH)) => {
                if self.page + 1 >= STEP_COUNT {
                    self.close_window(ctx);
                } else {
                    self.set_page(self.page + 1)?;
                }
            }
            Action::Toggled(ElementId(SHOW_ALL_DISCLOSURE), expanded) => {
                self.show_all_shortcuts = expanded;
                self.render()?;
            }
            Action::Activated(ElementId(id))
                if (THEME_MODE_BASE..THEME_MODE_BASE + 3).contains(&id) =>
            {
                let mut next = self.settings.clone();
                next.theme_mode = match id - THEME_MODE_BASE {
                    0 => ConfigTheme::System,
                    1 => ConfigTheme::Dark,
                    _ => ConfigTheme::Light,
                };
                self.save_updated_settings(next, "Updated theme mode.")?;
            }
            Action::Activated(ElementId(id))
                if (CONTRAST_BASE..CONTRAST_BASE + 2).contains(&id) =>
            {
                let mut next = self.settings.clone();
                next.contrast = if id == CONTRAST_BASE {
                    ContrastPreference::Standard
                } else {
                    ContrastPreference::High
                };
                self.save_updated_settings(next, "Updated contrast preference.")?;
            }
            Action::Activated(ElementId(id)) if (CHROMA_BASE..CHROMA_BASE + 2).contains(&id) => {
                let mut next = self.settings.clone();
                next.chroma = if id == CHROMA_BASE {
                    ChromaPreference::FullColor
                } else {
                    ChromaPreference::Monochrome
                };
                self.save_updated_settings(next, "Updated color accent preference.")?;
            }
            Action::Activated(ElementId(id)) if (MODKEY_BASE..MODKEY_BASE + 2).contains(&id) => {
                let mut next = self.settings.clone();
                next.modkey = if id == MODKEY_BASE {
                    "Super".into()
                } else {
                    "Alt".into()
                };
                self.save_updated_settings(next, "Updated primary modifier.")?;
            }
            Action::Activated(ElementId(BTN_RESET_DEFAULTS)) => {
                self.reset_welcome_defaults()?;
            }
            Action::Activated(ElementId(BTN_OPEN_SETTINGS)) => {
                self.open_settings_app()?;
            }
            Action::Activated(ElementId(BTN_STAR_GITHUB)) => {
                self.starred_github = true;
                self.open_external_link(GITHUB_REPO_URL, ctx)?;
            }
            Action::OpenLink(_, target) => {
                self.open_external_link(&target, ctx)?;
            }
            _ => {}
        }
        ctx.request_redraw();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::{SnapshotFrame, WindowFrame, WorkspaceFrame};
    use knave_ui::toolkit::{KeyModifiers, Widget};
    use std::fs;

    fn collect_text(element: &knave_ui::toolkit::Element, out: &mut Vec<String>) {
        match &element.widget {
            Widget::Text(text)
            | Widget::Button(text)
            | Widget::Selectable { label: text, .. }
            | Widget::Disclosure { label: text, .. }
            | Widget::Link { label: text, .. } => {
                if !text.is_empty() {
                    out.push(text.clone());
                }
            }
            Widget::Paragraph(spans) => {
                let joined: String = spans.iter().map(|s| s.text.as_str()).collect();
                if !joined.is_empty() {
                    out.push(joined);
                }
            }
            _ => {}
        }
        for child in &element.children {
            collect_text(child, out);
        }
    }

    #[test]
    fn all_five_pages_render_across_all_theme_policies() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = dir.path().join("config.toml");
        let mut app = WelcomeApp::new(false, None, ConfigStore::AtPath(cfg), false).unwrap();

        for scheme in [Theme::Dark, Theme::Light] {
            for contrast in [
                knave_ui::toolkit::Contrast::Standard,
                knave_ui::toolkit::Contrast::High,
            ] {
                for chroma in [
                    knave_ui::toolkit::Chroma::FullColor,
                    knave_ui::toolkit::Chroma::Monochrome,
                ] {
                    app.scene
                        .set_theme_policy_stylesheets(
                            ThemePolicy::new(scheme, contrast, chroma),
                            "",
                            "",
                        )
                        .unwrap();
                    app.light_theme = scheme == Theme::Light;
                    for page in 0..STEP_COUNT {
                        app.page = page;
                        app.show_all_shortcuts = page == 2;
                        app.render().unwrap();
                    }
                }
            }
        }
    }

    #[test]
    fn keyboard_and_step_navigation_and_first_login_marker_work() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = dir.path().join("config.toml");
        let marker = dir.path().join("state/knave/welcome-seen");

        let mut app =
            WelcomeApp::new(true, Some(marker.clone()), ConfigStore::AtPath(cfg), false).unwrap();
        let mut ctx = AppContext::headless([880.0, 620.0], 1.0);

        assert_eq!(app.page, 0);
        assert!(
            app.key_event(
                &KeyEvent::new(Key::Right, true, false, KeyModifiers::default()),
                &mut ctx
            )
            .unwrap()
        );
        assert_eq!(app.page, 1);
        assert!(
            app.key_event(
                &KeyEvent::new(Key::Character('5'), true, false, KeyModifiers::default()),
                &mut ctx,
            )
            .unwrap()
        );
        assert_eq!(app.page, 4);
        assert!(
            app.key_event(
                &KeyEvent::new(Key::Left, true, false, KeyModifiers::default()),
                &mut ctx
            )
            .unwrap()
        );
        assert_eq!(app.page, 3);

        app.action(Action::Activated(ElementId(STEP_BASE + 4)), &mut ctx)
            .unwrap();
        assert_eq!(app.page, 4);

        assert!(!state::is_seen(&marker));
        app.action(Action::Activated(ElementId(BTN_NEXT_FINISH)), &mut ctx)
            .unwrap();
        assert!(ctx.is_close_requested());
        assert!(state::is_seen(&marker));

        // Escape on skip also records marker cleanly.
        let marker2 = dir.path().join("state/knave/welcome-seen-2");
        let mut app2 = WelcomeApp::new(
            true,
            Some(marker2.clone()),
            ConfigStore::AtPath(dir.path().join("c2.toml")),
            false,
        )
        .unwrap();
        let mut ctx2 = AppContext::headless([880.0, 620.0], 1.0);
        app2.key_event(
            &KeyEvent::new(Key::Escape, true, false, KeyModifiers::default()),
            &mut ctx2,
        )
        .unwrap();
        assert!(ctx2.is_close_requested());
        assert!(state::is_seen(&marker2));
    }

    #[test]
    fn page_four_edits_and_scoped_reset_preserve_unrelated_settings() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = dir.path().join("config.toml");
        fs::write(
            &cfg,
            "# keep me\n[appearance.theme]\ntheme = 'ocean'\n[compositor.layout]\nmaster_percent = 62\n",
        )
        .unwrap();
        let mut app =
            WelcomeApp::new(false, None, ConfigStore::AtPath(cfg.clone()), false).unwrap();
        let mut ctx = AppContext::headless([880.0, 620.0], 1.0);

        // Select Light theme (THEME_MODE_BASE + 2) and Alt modkey (MODKEY_BASE + 1).
        app.action(Action::Activated(ElementId(THEME_MODE_BASE + 2)), &mut ctx)
            .unwrap();
        app.action(Action::Activated(ElementId(MODKEY_BASE + 1)), &mut ctx)
            .unwrap();
        assert_eq!(app.settings.theme_mode, ConfigTheme::Light);
        assert_eq!(app.settings.modkey, "Alt");
        assert_eq!(app.shortcuts.modkey, "Alt");
        assert!(app.light_theme);

        // Reset to defaults resets ONLY the 4 welcome fields.
        app.action(Action::Activated(ElementId(BTN_RESET_DEFAULTS)), &mut ctx)
            .unwrap();
        assert!(app.settings.is_at_welcome_defaults());
        assert_eq!(app.shortcuts.modkey, "Super");
        assert!(!app.light_theme);

        let saved = fs::read_to_string(&cfg).unwrap();
        assert!(saved.contains("# keep me"));
        assert!(saved.contains("theme = 'ocean'"));
        assert!(saved.contains("master_percent = 62"));
    }

    #[test]
    fn live_checklist_and_help_page_content_rules_hold() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = dir.path().join("config.toml");
        let app = WelcomeApp::new(false, None, ConfigStore::AtPath(cfg), false).unwrap();

        let mut live = app.live.clone();
        let f1 = SnapshotFrame {
            overview_visible: false,
            workspaces: vec![WorkspaceFrame {
                workspace: 1,
                active: true,
            }],
            windows: vec![WindowFrame {
                pid: Some(123),
                app_id: APP_ID.into(),
                floating: false,
            }],
        };
        assert!(live.observe_snapshot(&f1, 123, APP_ID));
        assert!(live.connected);
        assert!(!live.tried_overview);

        let f2 = SnapshotFrame {
            overview_visible: true,
            workspaces: vec![WorkspaceFrame {
                workspace: 2,
                active: true,
            }],
            windows: vec![WindowFrame {
                pid: Some(123),
                app_id: APP_ID.into(),
                floating: true,
            }],
        };
        assert!(live.observe_snapshot(&f2, 123, APP_ID));
        assert!(live.tried_overview);
        assert!(live.tried_workspace_switch);
        assert!(live.tried_toggle_floating);

        // Verify Help page (and all pages) contain no CLI commands or config file paths.
        for page in 0..STEP_COUNT {
            let view = PageView {
                page,
                demo: &app.demo,
                light_theme: false,
                starred_github: false,
                settings: &app.settings,
                shortcuts: &app.shortcuts,
                live: &live,
                show_all_shortcuts: page == 2,
                status: None,
                status_is_error: false,
                config_warning: None,
                logo_dark: app.logo_dark.as_ref(),
                logo_light: app.logo_light.as_ref(),
                github_dark: app.github_dark.as_ref(),
                github_light: app.github_light.as_ref(),
                star_outline: app.star_outline.as_ref(),
                star_filled: app.star_filled.as_ref(),
            };
            let root = pages::build_scene_root(&view);
            let mut texts = Vec::new();
            collect_text(&root, &mut texts);
            let combined = texts.join("\n").to_lowercase();
            assert!(!combined.contains("config.toml"));
            assert!(!combined.contains("~/.config"));
            assert!(!combined.contains("knave config"));
            assert!(!combined.contains("knave reload"));
            assert!(!combined.contains("knave dispatch"));
        }
    }
}
