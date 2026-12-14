use std::path::PathBuf;

use knave_app::{ThemeProvider, ThemeSelection};
use knave_config::{ChromaPreference, Config, ConfigDocument, ContrastPreference};
use knave_ui::toolkit::{Chroma, Contrast, Theme, ThemePolicy, theme_file};

pub struct DesktopTheme;

pub fn selection_for_config(config: &Config) -> Result<ThemeSelection, String> {
    let appearance = &config.appearance;
    let theme = match appearance.theme {
        knave_config::Theme::Light => Theme::Light,
        knave_config::Theme::Dark | knave_config::Theme::System => Theme::Dark,
    };
    let contrast = match appearance.contrast {
        ContrastPreference::Standard => Contrast::Standard,
        ContrastPreference::High => Contrast::High,
    };
    let chroma = match appearance.chroma {
        ChromaPreference::FullColor => Chroma::FullColor,
        ChromaPreference::Monochrome => Chroma::Monochrome,
    };
    let policy = ThemePolicy::new(theme, contrast, chroma);
    let stylesheet = theme_file::data_home()
        .ok()
        .and_then(|home| theme_file::theme_css_path(home, &appearance.theme_name, theme).ok())
        .and_then(|path| theme_file::load_css(&path).ok().flatten())
        .unwrap_or_default();
    Ok(ThemeSelection::new(policy, stylesheet))
}

impl ThemeProvider for DesktopTheme {
    fn load(&self) -> Result<ThemeSelection, String> {
        let config = ConfigDocument::at_default_path()
            .map(|doc| doc.config().clone())
            .unwrap_or_default();
        selection_for_config(&config)
    }

    fn watch_paths(&self) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        if let Ok(path) = ConfigDocument::default_path() {
            paths.push(path);
        }
        paths.extend(ConfigDocument::system_paths());
        if let Ok(data) = theme_file::data_home() {
            let theme_name = ConfigDocument::at_default_path()
                .map(|doc| doc.config().appearance.theme_name.clone())
                .unwrap_or_else(|_| "knave".to_string());
            for variant in [Theme::Dark, Theme::Light] {
                if let Ok(css_path) = theme_file::theme_css_path(&data, &theme_name, variant) {
                    paths.push(css_path);
                }
            }
        }
        paths
    }
}
