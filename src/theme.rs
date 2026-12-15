use std::path::{Path, PathBuf};

use knave_app::{ThemeProvider, ThemeSelection};
use knave_config::{AppearanceConfig, ChromaPreference, Config, ConfigDocument};
use knave_ui::toolkit::{Chroma, Contrast, Theme, ThemePolicy, theme_file};

pub struct DesktopTheme;

/// Resolve the toolkit policy from Knave's canonical effective appearance.
pub fn policy_for_appearance(appearance: &AppearanceConfig) -> ThemePolicy {
    let theme = if appearance.effective_theme().is_light() {
        Theme::Light
    } else {
        Theme::Dark
    };
    let contrast = if appearance.high_contrast() {
        Contrast::High
    } else {
        Contrast::Standard
    };
    let chroma = match appearance.chroma {
        ChromaPreference::FullColor => Chroma::FullColor,
        ChromaPreference::Monochrome => Chroma::Monochrome,
    };
    ThemePolicy::new(theme, contrast, chroma)
}

pub fn selection_for_config(config: &Config) -> Result<ThemeSelection, String> {
    let appearance = &config.appearance;
    let policy = policy_for_appearance(appearance);
    let stylesheet = theme_file::data_home()
        .ok()
        .and_then(|home| {
            theme_file::theme_css_path(home, &appearance.theme_name, policy.scheme).ok()
        })
        .and_then(|path| theme_file::load_css(&path).ok().flatten())
        .unwrap_or_default();
    Ok(ThemeSelection::new(policy, stylesheet))
}

/// Paths whose changes can alter the effective theme: the user config, every
/// system layer, and both CSS variants so a mode switch picks up either file.
fn watch_paths_for(
    user_config: Option<PathBuf>,
    system_configs: Vec<PathBuf>,
    data_home: Option<&Path>,
    theme_name: &str,
) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = user_config.into_iter().chain(system_configs).collect();
    if let Some(data) = data_home {
        for variant in [Theme::Dark, Theme::Light] {
            if let Ok(css_path) = theme_file::theme_css_path(data, theme_name, variant) {
                paths.push(css_path);
            }
        }
    }
    paths
}

impl ThemeProvider for DesktopTheme {
    fn load(&self) -> Result<ThemeSelection, String> {
        let config = ConfigDocument::at_default_path()
            .map(|doc| doc.config().clone())
            .unwrap_or_default();
        selection_for_config(&config)
    }

    fn watch_paths(&self) -> Vec<PathBuf> {
        let theme_name = ConfigDocument::at_default_path()
            .map(|doc| doc.config().appearance.theme_name.clone())
            .unwrap_or_else(|_| AppearanceConfig::default().theme_name);
        let data = theme_file::data_home().ok();
        watch_paths_for(
            ConfigDocument::default_path().ok(),
            ConfigDocument::system_paths(),
            data.as_deref(),
            &theme_name,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knave_config::{ContrastPreference, Theme as ConfigTheme};

    fn appearance(
        theme: ConfigTheme,
        contrast: ContrastPreference,
        chroma: ChromaPreference,
    ) -> AppearanceConfig {
        AppearanceConfig {
            theme,
            contrast,
            chroma,
            ..AppearanceConfig::default()
        }
    }

    #[test]
    fn system_mode_resolves_to_knave_effective_dark() {
        let policy = policy_for_appearance(&appearance(
            ConfigTheme::System,
            ContrastPreference::Standard,
            ChromaPreference::FullColor,
        ));
        assert_eq!(policy.scheme, Theme::Dark);
        assert_eq!(policy.contrast, Contrast::Standard);
        assert_eq!(policy.chroma, Chroma::FullColor);
    }

    #[test]
    fn explicit_modes_resolve_to_matching_scheme() {
        for (mode, expected) in [
            (ConfigTheme::Dark, Theme::Dark),
            (ConfigTheme::Light, Theme::Light),
        ] {
            let policy = policy_for_appearance(&appearance(
                mode,
                ContrastPreference::Standard,
                ChromaPreference::FullColor,
            ));
            assert_eq!(policy.scheme, expected, "{mode:?}");
        }
    }

    #[test]
    fn contrast_and_chroma_follow_appearance() {
        let policy = policy_for_appearance(&appearance(
            ConfigTheme::Light,
            ContrastPreference::High,
            ChromaPreference::Monochrome,
        ));
        assert_eq!(policy.scheme, Theme::Light);
        assert_eq!(policy.contrast, Contrast::High);
        assert_eq!(policy.chroma, Chroma::Monochrome);
    }

    #[test]
    fn selection_for_config_uses_effective_policy() {
        let mut config = Config::default();
        config.appearance.theme = ConfigTheme::Light;
        config.appearance.contrast = ContrastPreference::High;
        let selection = selection_for_config(&config).expect("selection");
        assert_eq!(selection.policy, policy_for_appearance(&config.appearance));
    }

    #[test]
    fn watch_paths_cover_config_layers_and_both_css_variants() {
        let user = PathBuf::from("/user/knave/config.toml");
        let system = vec![
            PathBuf::from("/etc/xdg/knave/config.toml"),
            PathBuf::from("/usr/share/knave/config.toml"),
        ];
        let data = Path::new("/data");
        let paths = watch_paths_for(Some(user.clone()), system.clone(), Some(data), "knave");

        assert_eq!(paths[0], user);
        assert_eq!(&paths[1..3], system.as_slice());
        for variant in [Theme::Dark, Theme::Light] {
            let css = theme_file::theme_css_path(data, "knave", variant).expect("css path");
            assert!(paths.contains(&css), "missing {css:?}");
        }
        assert_eq!(paths.len(), 5);
    }

    #[test]
    fn watch_paths_skip_missing_user_config_and_data_home() {
        let system = vec![PathBuf::from("/etc/xdg/knave/config.toml")];
        assert_eq!(watch_paths_for(None, system.clone(), None, "knave"), system);
    }
}
