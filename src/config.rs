use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use knave_config::{
    ChromaPreference, Config, ConfigDocument, ContrastPreference, Theme, bar::BarPosition,
    gesture::GestureBinding,
};
use toml_edit::{DocumentMut, Item, Table, value};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WelcomeSettings {
    pub theme_mode: Theme,
    pub contrast: ContrastPreference,
    pub chroma: ChromaPreference,
    pub modkey: String,
    pub bar_position: BarPosition,
    pub master_percent: u8,
    pub gestures: Vec<GestureBinding>,
}

impl Default for WelcomeSettings {
    fn default() -> Self {
        let config = Config::default();
        Self::from_config(&config)
    }
}

impl WelcomeSettings {
    pub fn from_config(config: &Config) -> Self {
        Self {
            theme_mode: config.appearance.theme,
            contrast: config.appearance.contrast,
            chroma: config.appearance.chroma,
            modkey: normalize_modkey(&config.compositor.modkey),
            bar_position: config.shell.bar.position,
            master_percent: config.compositor.layout.master_percent,
            gestures: config.compositor.gesture.bind.clone(),
        }
    }

    pub fn is_at_welcome_defaults(&self) -> bool {
        self.theme_mode == Theme::default()
            && self.contrast == ContrastPreference::Standard
            && self.chroma == ChromaPreference::FullColor
            && self.modkey.eq_ignore_ascii_case("Super")
    }
}

fn normalize_modkey(raw: &str) -> String {
    if raw.eq_ignore_ascii_case("alt") {
        "Alt".to_string()
    } else {
        "Super".to_string()
    }
}

#[derive(Clone, Debug)]
pub enum ConfigStore {
    Default,
    #[cfg_attr(not(test), allow(dead_code))]
    AtPath(PathBuf),
}

impl ConfigStore {
    pub fn open_document(&self) -> Result<ConfigDocument, String> {
        match self {
            Self::Default => ConfigDocument::at_default_path().map_err(|error| error.to_string()),
            Self::AtPath(path) => ConfigDocument::load(path).map_err(|error| error.to_string()),
        }
    }

    pub fn load_or_default(&self) -> (Config, WelcomeSettings, Option<String>) {
        match self.open_document() {
            Ok(doc) => {
                let config = doc.config().clone();
                let settings = WelcomeSettings::from_config(&config);
                (config, settings, None)
            }
            Err(error) => {
                let config = Config::default();
                let settings = WelcomeSettings::from_config(&config);
                (config, settings, Some(error))
            }
        }
    }

    pub fn save_welcome_settings(&self, next: &WelcomeSettings) -> Result<Config, String> {
        let doc = self.open_document()?;
        let _lock = lock_directory(doc.path())?;
        let doc = self.open_document()?;
        let source = read_optional(doc.path()).map_err(|error| error.to_string())?;
        let mut edited: DocumentMut = source
            .parse()
            .map_err(|error| format!("invalid {}: {error}", doc.path().display()))?;

        let current = WelcomeSettings::from_config(doc.config());
        if next.theme_mode != current.theme_mode {
            set_nested_value(
                &mut edited,
                &["appearance", "theme", "mode"],
                value(next.theme_mode.as_str()),
            )?;
        }
        if next.contrast != current.contrast {
            set_nested_value(
                &mut edited,
                &["appearance", "theme", "contrast"],
                value(next.contrast.as_str()),
            )?;
        }
        if next.chroma != current.chroma {
            set_nested_value(
                &mut edited,
                &["appearance", "theme", "chroma"],
                value(next.chroma.as_str()),
            )?;
        }
        let next_modkey = normalize_modkey(&next.modkey);
        if next_modkey != current.modkey {
            set_nested_value(&mut edited, &["compositor", "modkey"], value(next_modkey))?;
        }

        let updated = edited.to_string();
        let validated = doc
            .with_user_source(&updated)
            .map_err(|error| error.to_string())?;

        if updated != source {
            atomic_write(doc.path(), updated.as_bytes()).map_err(|error| error.to_string())?;
        }
        Ok(validated.config().clone())
    }

    pub fn reset_welcome_defaults(&self) -> Result<Config, String> {
        let doc = self.open_document()?;
        let _lock = lock_directory(doc.path())?;
        let doc = self.open_document()?;
        let source = read_optional(doc.path()).map_err(|error| error.to_string())?;
        let mut edited: DocumentMut = source
            .parse()
            .map_err(|error| format!("invalid {}: {error}", doc.path().display()))?;

        remove_nested_key(&mut edited, &["appearance", "theme", "mode"]);
        remove_nested_key(&mut edited, &["appearance", "theme", "contrast"]);
        remove_nested_key(&mut edited, &["appearance", "theme", "chroma"]);
        remove_nested_key(&mut edited, &["compositor", "modkey"]);

        // If an inherited XDG system layer sets any welcome field away from Knave's
        // built-in default, write the built-in default explicitly as a user override.
        let candidate = edited.to_string();
        let after_removal = doc
            .with_user_source(&candidate)
            .map_err(|error| error.to_string())?;

        if after_removal.config().appearance.theme != Theme::default() {
            set_nested_value(
                &mut edited,
                &["appearance", "theme", "mode"],
                value(Theme::default().as_str()),
            )?;
        }
        if after_removal.config().appearance.contrast != ContrastPreference::Standard {
            set_nested_value(
                &mut edited,
                &["appearance", "theme", "contrast"],
                value(ContrastPreference::Standard.as_str()),
            )?;
        }
        if after_removal.config().appearance.chroma != ChromaPreference::FullColor {
            set_nested_value(
                &mut edited,
                &["appearance", "theme", "chroma"],
                value(ChromaPreference::FullColor.as_str()),
            )?;
        }
        if !after_removal
            .config()
            .compositor
            .modkey
            .eq_ignore_ascii_case("Super")
        {
            set_nested_value(&mut edited, &["compositor", "modkey"], value("Super"))?;
        }

        let updated = edited.to_string();
        let validated = doc
            .with_user_source(&updated)
            .map_err(|error| error.to_string())?;

        if updated != source {
            atomic_write(doc.path(), updated.as_bytes()).map_err(|error| error.to_string())?;
        }
        Ok(validated.config().clone())
    }
}

pub fn trigger_reload() -> Option<String> {
    let output = Command::new("knave")
        .arg("reload")
        .stdin(Stdio::null())
        .output();
    match output {
        Ok(output) if output.status.success() => None,
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            if stderr.contains("no active Knave desktop socket")
                || stderr.contains("XDG_RUNTIME_DIR")
            {
                None
            } else if stderr.is_empty() {
                Some("Saved settings; live desktop reload returned an error.".into())
            } else {
                Some(format!("Saved settings; reload notice: {stderr}"))
            }
        }
        Err(_) => None,
    }
}

fn read_optional(path: &Path) -> io::Result<String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(error),
    }
}

fn set_nested_value(document: &mut DocumentMut, keys: &[&str], val: Item) -> Result<(), String> {
    let Some((&leaf, parents)) = keys.split_last() else {
        return Err("missing configuration key".into());
    };
    let mut table = document.as_table_mut();
    for &key in parents {
        if let Some(inline) = table.get(key).and_then(Item::as_inline_table).cloned() {
            table.insert(key, Item::Table(inline.into_table()));
        }
        if !table.contains_key(key) {
            let mut created = Table::new();
            created.set_implicit(parents.len() > 1);
            table.insert(key, Item::Table(created));
        }
        table = table
            .get_mut(key)
            .and_then(Item::as_table_mut)
            .ok_or_else(|| format!("expected [{key}] to be a TOML table"))?;
    }
    table.insert(leaf, val);
    Ok(())
}

fn remove_nested_key(document: &mut DocumentMut, keys: &[&str]) {
    let Some((&leaf, parents)) = keys.split_last() else {
        return;
    };
    let mut current: &mut Item = document.as_item_mut();
    for &key in parents {
        if let Some(inline) = current
            .as_table()
            .and_then(|tbl| tbl.get(key))
            .and_then(Item::as_inline_table)
            .cloned()
            && let Some(tbl) = current.as_table_mut()
        {
            tbl.insert(key, Item::Table(inline.into_table()));
        }
        let Some(next) = current.get_mut(key) else {
            return;
        };
        current = next;
    }
    if let Some(table) = current.as_table_like_mut() {
        table.remove(leaf);
    }
}

fn lock_directory(path: &Path) -> Result<File, String> {
    let target = match fs::canonicalize(path) {
        Ok(resolved) => resolved,
        Err(error) if error.kind() == io::ErrorKind::NotFound && !path.is_symlink() => {
            std::path::absolute(path).map_err(|err| err.to_string())?
        }
        Err(error) => return Err(error.to_string()),
    };
    let parent = target
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .ok_or_else(|| "configuration path has no parent directory".to_string())?;
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    let dir = File::open(parent).map_err(|error| error.to_string())?;
    let deadline = Instant::now() + Duration::from_millis(250);
    loop {
        match dir.try_lock() {
            Ok(()) => return Ok(dir),
            Err(fs::TryLockError::WouldBlock) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(fs::TryLockError::WouldBlock) => {
                return Err("Another application is updating settings. Try again.".into());
            }
            Err(fs::TryLockError::Error(error)) => return Err(error.to_string()),
        }
    }
}

fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let target = match fs::canonicalize(path) {
        Ok(resolved) => resolved,
        Err(error) if error.kind() == io::ErrorKind::NotFound && !path.is_symlink() => {
            path.to_path_buf()
        }
        Err(error) => return Err(error),
    };
    let parent = target
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    if let Ok(metadata) = fs::metadata(&target) {
        temp.as_file().set_permissions(metadata.permissions())?;
    }
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    temp.persist(&target).map_err(|error| error.error)?;
    let dir = File::open(parent)?;
    let _ = dir.sync_all();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_and_scoped_reset_preserve_comments_and_unrelated_settings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let original = "\
# Personal Knave configuration
extra_flag = true

[appearance.theme]
theme = 'my-custom-theme'
mode = 'dark'

[compositor.layout]
master_percent = 60

[[compositor.bind]]
keys = 'MOD+SPACE'
dispatch = 'exec'
args = ['fuzzel']
";
        fs::write(&path, original).unwrap();
        let store = ConfigStore::AtPath(path.clone());

        let (_, loaded, err) = store.load_or_default();
        assert!(err.is_none());
        assert_eq!(loaded.theme_mode, Theme::Dark);
        assert_eq!(loaded.modkey, "Super");
        assert_eq!(loaded.master_percent, 60);

        let mut updated = loaded.clone();
        updated.theme_mode = Theme::Light;
        updated.contrast = ContrastPreference::High;
        updated.chroma = ChromaPreference::Monochrome;
        updated.modkey = "Alt".into();

        let saved_cfg = store.save_welcome_settings(&updated).unwrap();
        assert_eq!(saved_cfg.appearance.theme, Theme::Light);
        assert_eq!(saved_cfg.appearance.contrast, ContrastPreference::High);
        assert_eq!(saved_cfg.appearance.chroma, ChromaPreference::Monochrome);
        assert_eq!(saved_cfg.compositor.modkey, "Alt");
        assert_eq!(saved_cfg.appearance.theme_name, "my-custom-theme");
        assert_eq!(saved_cfg.compositor.layout.master_percent, 60);
        assert_eq!(saved_cfg.compositor.bind.len(), 1);

        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("# Personal Knave configuration"));
        assert!(text.contains("extra_flag = true"));
        assert!(text.contains("theme = 'my-custom-theme'"));
        assert!(text.contains("master_percent = 60"));
        assert!(text.contains("args = ['fuzzel']"));

        let reset_cfg = store.reset_welcome_defaults().unwrap();
        assert_eq!(reset_cfg.appearance.theme, Theme::default());
        assert_eq!(reset_cfg.appearance.contrast, ContrastPreference::Standard);
        assert_eq!(reset_cfg.appearance.chroma, ChromaPreference::FullColor);
        assert_eq!(reset_cfg.compositor.modkey, "Super");
        // Unrelated user settings MUST stay untouched by Reset to defaults.
        assert_eq!(reset_cfg.appearance.theme_name, "my-custom-theme");
        assert_eq!(reset_cfg.compositor.layout.master_percent, 60);
        assert_eq!(reset_cfg.compositor.bind.len(), 1);

        let reset_text = fs::read_to_string(&path).unwrap();
        assert!(reset_text.contains("# Personal Knave configuration"));
        assert!(reset_text.contains("extra_flag = true"));
        assert!(reset_text.contains("theme = 'my-custom-theme'"));
        assert!(reset_text.contains("master_percent = 60"));
    }

    #[test]
    fn writing_into_missing_file_adds_only_changed_keys() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("knave/config.toml");
        let store = ConfigStore::AtPath(path.clone());

        let next = WelcomeSettings {
            modkey: "Alt".into(),
            ..Default::default()
        };
        let cfg = store.save_welcome_settings(&next).unwrap();
        assert_eq!(cfg.compositor.modkey, "Alt");

        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("modkey = \"Alt\""));
        assert!(!text.contains("quick_settings"));
        assert!(!text.contains("wallpaper"));
    }

    #[test]
    fn invalid_config_is_not_overwritten_on_save_or_reset() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let broken = "[compositor.layout]\nmaster_percent = 999\n";
        fs::write(&path, broken).unwrap();
        let store = ConfigStore::AtPath(path.clone());

        let (_, _, err) = store.load_or_default();
        assert!(err.is_some());
        assert!(
            store
                .save_welcome_settings(&WelcomeSettings::default())
                .is_err()
        );
        assert!(store.reset_welcome_defaults().is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), broken);
    }

    #[test]
    fn xdg_layered_config_overrides_and_resets_properly() {
        let dir = tempfile::tempdir().unwrap();
        let sys_dir = dir.path().join("sys/knave");
        let usr_dir = dir.path().join("usr");
        fs::create_dir_all(&sys_dir).unwrap();
        fs::create_dir_all(usr_dir.join("knave")).unwrap();
        fs::write(
            sys_dir.join("config.toml"),
            "[compositor]\nmodkey = 'Alt'\n[appearance.theme]\nmode = 'light'\n",
        )
        .unwrap();
        let user_file = usr_dir.join("knave/config.toml");
        let _ = user_file;

        // Verify ConfigDocument::at_default_path uses XDG_CONFIG_DIRS / XDG_CONFIG_HOME
        // only when KNAVE_CONFIG is unset; use a mutex or isolated direct check via
        // with_user_source on a temporary system layer isn't exposed directly, so test
        // system-layer reset semantics via env lock safely.
        static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = ENV_LOCK.lock().unwrap();
        let prev_knave = std::env::var_os("KNAVE_CONFIG");
        let prev_home = std::env::var_os("XDG_CONFIG_HOME");
        let prev_dirs = std::env::var_os("XDG_CONFIG_DIRS");

        unsafe {
            std::env::remove_var("KNAVE_CONFIG");
            std::env::set_var("XDG_CONFIG_HOME", &usr_dir);
            std::env::set_var("XDG_CONFIG_DIRS", dir.path().join("sys"));
        }

        let (_, loaded, err) = ConfigStore::Default.load_or_default();
        assert!(err.is_none());
        assert_eq!(loaded.modkey, "Alt");
        assert_eq!(loaded.theme_mode, Theme::Light);

        let reset = ConfigStore::Default.reset_welcome_defaults().unwrap();
        assert_eq!(reset.compositor.modkey, "Super");
        assert_eq!(reset.appearance.theme, Theme::default());
        assert!(WelcomeSettings::from_config(&reset).is_at_welcome_defaults());

        unsafe {
            if let Some(v) = prev_knave {
                std::env::set_var("KNAVE_CONFIG", v);
            } else {
                std::env::remove_var("KNAVE_CONFIG");
            }
            if let Some(v) = prev_home {
                std::env::set_var("XDG_CONFIG_HOME", v);
            } else {
                std::env::remove_var("XDG_CONFIG_HOME");
            }
            if let Some(v) = prev_dirs {
                std::env::set_var("XDG_CONFIG_DIRS", v);
            } else {
                std::env::remove_var("XDG_CONFIG_DIRS");
            }
        }
    }
}
