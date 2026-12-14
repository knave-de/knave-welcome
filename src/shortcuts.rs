use std::{
    collections::HashSet,
    process::{Command, Stdio},
};

use knave_config::Config;
use serde::Deserialize;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShortcutEntry {
    pub raw_keys: String,
    pub keys: String,
    pub dispatch: String,
    pub args: Vec<String>,
    pub custom: bool,
    pub description: String,
    pub category: ShortcutCategory,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ShortcutCategory {
    Desktop,
    Windows,
    Focus,
    Workspaces,
    Screenshots,
    Media,
    Custom,
}

impl ShortcutCategory {
    pub const fn title(self) -> &'static str {
        match self {
            Self::Desktop => "Desktop & Overview",
            Self::Windows => "Windows & Layout",
            Self::Focus => "Focus & Movement",
            Self::Workspaces => "Workspaces",
            Self::Screenshots => "Screenshots",
            Self::Media => "Media & Hardware",
            Self::Custom => "Custom Shortcuts",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShortcutRow {
    pub keys: String,
    pub label: String,
    pub custom: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShortcutGroup {
    pub title: &'static str,
    pub rows: Vec<ShortcutRow>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShortcutsCatalog {
    pub modkey: String,
    pub from_live_compositor: bool,
    pub entries: Vec<ShortcutEntry>,
}

#[derive(Deserialize)]
struct LiveKeybindsResponse {
    #[serde(rename = "type")]
    kind: String,
    payload: LiveKeybindsPayload,
}

#[derive(Deserialize)]
struct LiveKeybindsPayload {
    modkey: String,
    bindings: Vec<LiveBinding>,
}

#[derive(Deserialize)]
struct LiveBinding {
    raw_keys: String,
    keys: String,
    dispatch: String,
    #[serde(default)]
    args: Vec<String>,
    #[serde(default)]
    custom: bool,
}

impl ShortcutsCatalog {
    pub fn load(config: &Config) -> Self {
        if let Ok(output) = Command::new("knave")
            .arg("keybinds")
            .stdin(Stdio::null())
            .output()
            && output.status.success()
            && let Ok(text) = String::from_utf8(output.stdout)
            && let Some(catalog) = Self::from_live_json(&text)
        {
            return catalog;
        }
        Self::from_config(config)
    }

    pub fn from_live_json(json: &str) -> Option<Self> {
        let parsed: LiveKeybindsResponse = serde_json::from_str(json).ok()?;
        if parsed.kind != "keybinds" {
            return None;
        }
        let modkey = normalize_modkey(&parsed.payload.modkey);
        let entries = parsed
            .payload
            .bindings
            .into_iter()
            .map(|binding| {
                let category = classify_binding(&binding.dispatch, &binding.args);
                let description = describe_binding(&binding.dispatch, &binding.args);
                ShortcutEntry {
                    raw_keys: binding.raw_keys,
                    keys: binding.keys,
                    dispatch: binding.dispatch,
                    args: binding.args,
                    custom: binding.custom,
                    description,
                    category,
                }
            })
            .collect();
        Some(Self {
            modkey,
            from_live_compositor: true,
            entries,
        })
    }

    pub fn from_config(config: &Config) -> Self {
        let modkey = normalize_modkey(&config.compositor.modkey);
        let mut entries: Vec<ShortcutEntry> = default_specs()
            .into_iter()
            .map(|(raw_keys, dispatch, args)| {
                let args: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
                let category = classify_binding(dispatch, &args);
                let description = describe_binding(dispatch, &args);
                ShortcutEntry {
                    raw_keys: raw_keys.to_string(),
                    keys: format_keys(raw_keys, &modkey),
                    dispatch: dispatch.to_string(),
                    args,
                    custom: false,
                    description,
                    category,
                }
            })
            .collect();

        let mut overridden_sigs = HashSet::new();
        for bind in &config.compositor.bind {
            let sig = key_signature(&bind.keys, &modkey);
            if !overridden_sigs.insert(sig.clone()) {
                continue;
            }
            let formatted = format_keys(&bind.keys, &modkey);
            let category = classify_binding(&bind.dispatch, &bind.args);
            let description = describe_binding(&bind.dispatch, &bind.args);
            if let Some(existing) = entries
                .iter_mut()
                .find(|entry| key_signature(&entry.raw_keys, &modkey) == sig)
            {
                existing.raw_keys = bind.keys.clone();
                existing.keys = formatted;
                existing.dispatch = bind.dispatch.clone();
                existing.args = bind.args.clone();
                existing.custom = true;
                existing.category = category;
                existing.description = description;
            } else {
                entries.push(ShortcutEntry {
                    raw_keys: bind.keys.clone(),
                    keys: formatted,
                    dispatch: bind.dispatch.clone(),
                    args: bind.args.clone(),
                    custom: true,
                    description,
                    category,
                });
            }
        }

        Self {
            modkey,
            from_live_compositor: false,
            entries,
        }
    }

    pub fn find_dispatch(&self, dispatch: &str, args: &[&str]) -> Option<&ShortcutEntry> {
        self.entries.iter().find(|entry| {
            entry.dispatch == dispatch
                && entry.args.len() == args.len()
                && entry.args.iter().zip(args).all(|(a, b)| a == b)
        })
    }

    pub fn keys_for(&self, dispatch: &str, args: &[&str]) -> Option<(&str, bool)> {
        self.find_dispatch(dispatch, args)
            .map(|entry| (entry.keys.as_str(), entry.custom))
    }

    pub fn terminal_shortcut(&self) -> Option<(&str, String, bool)> {
        self.entries
            .iter()
            .find(|entry| {
                entry.dispatch == "exec"
                    && entry
                        .args
                        .first()
                        .is_some_and(|cmd| is_terminal_binary(cmd))
            })
            .map(|entry| {
                let program = entry.args.first().map(String::as_str).unwrap_or("terminal");
                (
                    entry.keys.as_str(),
                    format!("Launch terminal ({program})"),
                    entry.custom,
                )
            })
    }

    pub fn essential_groups(&self) -> Vec<ShortcutGroup> {
        let mut desktop = Vec::new();
        if let Some((keys, custom)) = self.keys_for("toggle-overview", &[]) {
            desktop.push(ShortcutRow {
                keys: keys.into(),
                label: "Toggle Overview & launcher".into(),
                custom,
            });
        }
        if let Some((keys, label, custom)) = self.terminal_shortcut() {
            desktop.push(ShortcutRow {
                keys: keys.into(),
                label,
                custom,
            });
        }
        if let Some((keys, custom)) = self.keys_for("lock", &[]) {
            desktop.push(ShortcutRow {
                keys: keys.into(),
                label: "Lock screen".into(),
                custom,
            });
        }

        let mut windows = Vec::new();
        for (dispatch, args, label) in [
            ("close", &[][..], "Close focused window"),
            ("toggle-floating", &[][..], "Toggle floating / tiled"),
            ("toggle-maximize", &[][..], "Toggle maximize"),
            ("minimize", &[][..], "Minimize window"),
            ("restore-minimized", &[][..], "Restore minimized window"),
            ("move-window", &["pointer"][..], "Move window / swap tile"),
            (
                "resize-window",
                &["pointer"][..],
                "Resize window / master split",
            ),
        ] {
            if let Some((keys, custom)) = self.keys_for(dispatch, args) {
                windows.push(ShortcutRow {
                    keys: keys.into(),
                    label: label.into(),
                    custom,
                });
            }
        }
        if let (Some((dec_keys, dec_c)), Some((inc_keys, inc_c))) = (
            self.keys_for("resize-master", &["-5"]),
            self.keys_for("resize-master", &["5"]),
        ) {
            windows.push(ShortcutRow {
                keys: format!("{dec_keys} / {inc_keys}"),
                label: "Resize master split (-5% / +5%)".into(),
                custom: dec_c || inc_c,
            });
        }
        if let Some((keys, custom)) = self.keys_for("reset-master", &[]) {
            windows.push(ShortcutRow {
                keys: keys.into(),
                label: "Reset master split".into(),
                custom,
            });
        }

        let mut workspaces = Vec::new();
        if let (Some((prev_keys, prev_c)), Some((next_keys, next_c))) = (
            self.keys_for("previous-workspace", &[]),
            self.keys_for("next-workspace", &[]),
        ) {
            workspaces.push(ShortcutRow {
                keys: format!("{prev_keys} / {next_keys}"),
                label: "Previous / next workspace".into(),
                custom: prev_c || next_c,
            });
        }
        if let Some((keys, custom)) = self.keys_for("last-workspace", &[]) {
            workspaces.push(ShortcutRow {
                keys: keys.into(),
                label: "Return to last active workspace".into(),
                custom,
            });
        }
        workspaces.extend(self.workspace_summary_rows());

        let mut focus = Vec::new();
        if let (Some((next_k, next_c)), Some((prev_k, prev_c))) = (
            self.keys_for("focus-next", &[]),
            self.keys_for("focus-previous", &[]),
        ) {
            focus.push(ShortcutRow {
                keys: format!("{next_k} / {prev_k}"),
                label: "Cycle focus forward / backward".into(),
                custom: next_c || prev_c,
            });
        }
        focus.extend(self.directional_row(
            &["focus-left", "focus-down", "focus-up", "focus-right"],
            "Focus left / down / up / right",
        ));
        focus.extend(self.directional_row(
            &["move-left", "move-down", "move-up", "move-right"],
            "Move window left / down / up / right",
        ));

        vec![
            ShortcutGroup {
                title: "Desktop & Overview",
                rows: desktop,
            },
            ShortcutGroup {
                title: "Windows & Tiling",
                rows: windows,
            },
            ShortcutGroup {
                title: "Focus & Movement",
                rows: focus,
            },
            ShortcutGroup {
                title: "Workspaces",
                rows: workspaces,
            },
        ]
        .into_iter()
        .filter(|group| !group.rows.is_empty())
        .collect()
    }

    pub fn all_groups(&self) -> Vec<ShortcutGroup> {
        let mut result = Vec::new();
        let categories = [
            ShortcutCategory::Desktop,
            ShortcutCategory::Windows,
            ShortcutCategory::Focus,
            ShortcutCategory::Workspaces,
            ShortcutCategory::Screenshots,
            ShortcutCategory::Media,
            ShortcutCategory::Custom,
        ];
        for category in categories {
            let mut rows = Vec::new();
            if category == ShortcutCategory::Workspaces {
                for entry in &self.entries {
                    if entry.category == category
                        && entry.dispatch != "workspace"
                        && entry.dispatch != "move-to-workspace"
                    {
                        rows.push(ShortcutRow {
                            keys: entry.keys.clone(),
                            label: entry.description.clone(),
                            custom: entry.custom,
                        });
                    }
                }
                rows.extend(self.workspace_rows_for_full_list());
            } else {
                for entry in &self.entries {
                    if entry.category == category {
                        rows.push(ShortcutRow {
                            keys: entry.keys.clone(),
                            label: entry.description.clone(),
                            custom: entry.custom,
                        });
                    }
                }
            }
            if !rows.is_empty() {
                result.push(ShortcutGroup {
                    title: category.title(),
                    rows,
                });
            }
        }
        result
    }

    fn directional_row(&self, dispatches: &[&str; 4], label: &str) -> Option<ShortcutRow> {
        let found: Vec<(&str, bool)> = dispatches
            .iter()
            .filter_map(|dispatch| self.keys_for(dispatch, &[]))
            .collect();
        if found.len() != 4 {
            return None;
        }
        let custom = found.iter().any(|(_, is_custom)| *is_custom);
        let keys = compact_chord_series(&found.iter().map(|(k, _)| *k).collect::<Vec<_>>());
        Some(ShortcutRow {
            keys,
            label: label.into(),
            custom,
        })
    }

    fn workspace_summary_rows(&self) -> Vec<ShortcutRow> {
        let mut rows = Vec::new();
        if self.has_default_workspace_range("workspace", false) {
            rows.push(ShortcutRow {
                keys: format!("{}+1 .. {}+0", self.modkey, self.modkey),
                label: "Switch to workspace 1–10".into(),
                custom: false,
            });
        } else {
            for entry in self
                .entries
                .iter()
                .filter(|entry| entry.dispatch == "workspace" && entry.custom)
            {
                rows.push(ShortcutRow {
                    keys: entry.keys.clone(),
                    label: entry.description.clone(),
                    custom: true,
                });
            }
            rows.push(ShortcutRow {
                keys: format!("{}+1 .. {}+0", self.modkey, self.modkey),
                label: "Switch to numbered workspace".into(),
                custom: false,
            });
        }

        if self.has_default_workspace_range("move-to-workspace", true) {
            rows.push(ShortcutRow {
                keys: format!("{}+Shift+1 .. {}+Shift+0", self.modkey, self.modkey),
                label: "Move window to workspace 1–10".into(),
                custom: false,
            });
        } else {
            for entry in self
                .entries
                .iter()
                .filter(|entry| entry.dispatch == "move-to-workspace" && entry.custom)
            {
                rows.push(ShortcutRow {
                    keys: entry.keys.clone(),
                    label: entry.description.clone(),
                    custom: true,
                });
            }
        }
        rows
    }

    fn workspace_rows_for_full_list(&self) -> Vec<ShortcutRow> {
        let mut rows = Vec::new();
        if self.has_default_workspace_range("workspace", false) {
            rows.push(ShortcutRow {
                keys: format!("{}+1 .. {}+0", self.modkey, self.modkey),
                label: "Switch to workspace 1–10".into(),
                custom: false,
            });
        } else {
            for entry in self
                .entries
                .iter()
                .filter(|entry| entry.dispatch == "workspace")
            {
                rows.push(ShortcutRow {
                    keys: entry.keys.clone(),
                    label: entry.description.clone(),
                    custom: entry.custom,
                });
            }
        }
        if self.has_default_workspace_range("move-to-workspace", true) {
            rows.push(ShortcutRow {
                keys: format!("{}+Shift+1 .. {}+Shift+0", self.modkey, self.modkey),
                label: "Move window to workspace 1–10".into(),
                custom: false,
            });
        } else {
            for entry in self
                .entries
                .iter()
                .filter(|entry| entry.dispatch == "move-to-workspace")
            {
                rows.push(ShortcutRow {
                    keys: entry.keys.clone(),
                    label: entry.description.clone(),
                    custom: entry.custom,
                });
            }
        }
        rows
    }

    fn has_default_workspace_range(&self, dispatch: &str, with_shift: bool) -> bool {
        (1..=10).all(|ws| {
            let key = ws % 10;
            let expected_raw = if with_shift {
                format!("MOD+SHIFT+{key}")
            } else {
                format!("MOD+{key}")
            };
            let ws_arg = ws.to_string();
            self.entries.iter().any(|entry| {
                !entry.custom
                    && entry.dispatch == dispatch
                    && entry.args.as_slice() == [ws_arg.as_str()]
                    && entry.raw_keys == expected_raw
            })
        })
    }
}

fn compact_chord_series(chords: &[&str]) -> String {
    let split: Vec<(&str, &str)> = chords
        .iter()
        .map(|chord| match chord.rsplit_once('+') {
            Some((prefix, tail)) => (prefix, tail),
            None => ("", *chord),
        })
        .collect();
    if let Some((first_prefix, _)) = split.first()
        && !first_prefix.is_empty()
        && split.iter().all(|(prefix, _)| prefix == first_prefix)
    {
        let tails: Vec<&str> = split.iter().map(|(_, tail)| *tail).collect();
        return format!("{first_prefix}+{}", tails.join(" / "));
    }
    chords.join(" / ")
}

fn is_terminal_binary(cmd: &str) -> bool {
    let base = cmd.rsplit('/').next().unwrap_or(cmd);
    matches!(
        base,
        "kitty"
            | "alacritty"
            | "foot"
            | "wezterm"
            | "ghostty"
            | "xterm"
            | "konsole"
            | "gnome-terminal"
    )
}

fn normalize_modkey(raw: &str) -> String {
    if raw.eq_ignore_ascii_case("alt") {
        "Alt".to_string()
    } else {
        "Super".to_string()
    }
}

pub fn format_keys(raw: &str, modkey: &str) -> String {
    raw.split('+')
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .map(|token| match token.to_ascii_uppercase().as_str() {
            "MOD" => normalize_modkey(modkey),
            "CTRL" | "CONTROL" => "Ctrl".to_string(),
            "ALT" => "Alt".to_string(),
            "SHIFT" => "Shift".to_string(),
            "SUPER" | "LOGO" => "Super".to_string(),
            "BUTTON_LEFT" => "Left Drag".to_string(),
            "BUTTON_RIGHT" => "Right Drag".to_string(),
            "BUTTON_MIDDLE" => "Middle Click".to_string(),
            "RETURN" | "ENTER" => "Return".to_string(),
            "ESCAPE" | "ESC" => "Esc".to_string(),
            "SPACE" => "Space".to_string(),
            "GRAVE" | "TILDE" | "~" => "`".to_string(),
            "TAB" => "Tab".to_string(),
            "LEFT" => "Left".to_string(),
            "RIGHT" => "Right".to_string(),
            "UP" => "Up".to_string(),
            "DOWN" => "Down".to_string(),
            "PRINT" => "Print".to_string(),
            "BACKSPACE" => "Backspace".to_string(),
            upper if upper.len() == 1 && upper.chars().all(|c| c.is_ascii_alphabetic()) => {
                upper.to_string()
            }
            upper
                if upper.starts_with('F')
                    && upper.len() <= 3
                    && upper[1..].chars().all(|c| c.is_ascii_digit()) =>
            {
                upper.to_string()
            }
            _ => token.to_string(),
        })
        .collect::<Vec<_>>()
        .join("+")
}

fn key_signature(raw: &str, modkey: &str) -> String {
    let mod_is_alt = modkey.eq_ignore_ascii_case("alt");
    let mut ctrl = false;
    let mut alt = false;
    let mut shift = false;
    let mut super_key = false;
    let mut main_key = String::new();
    let mut token_count = 0usize;
    let mut has_mod = false;

    for token in raw.split('+').map(str::trim).filter(|t| !t.is_empty()) {
        token_count += 1;
        match token.to_ascii_uppercase().as_str() {
            "CTRL" | "CONTROL" => ctrl = true,
            "ALT" => alt = true,
            "SHIFT" => shift = true,
            "SUPER" | "LOGO" => super_key = true,
            "MOD" => {
                has_mod = true;
                if mod_is_alt {
                    alt = true;
                } else {
                    super_key = true;
                }
            }
            "ENTER" | "RETURN" => main_key = "RETURN".into(),
            "ESC" | "ESCAPE" => main_key = "ESCAPE".into(),
            "SPACE" => main_key = "SPACE".into(),
            "TILDE" | "~" | "GRAVE" => main_key = "GRAVE".into(),
            other => main_key = other.to_string(),
        }
    }
    if main_key.is_empty() && has_mod && token_count == 1 {
        main_key = if mod_is_alt {
            "MOD_ALT".into()
        } else {
            "MOD_SUPER".into()
        };
    }
    format!(
        "{}{}{}{}{}",
        if ctrl { "C+" } else { "" },
        if alt { "A+" } else { "" },
        if shift { "S+" } else { "" },
        if super_key { "M+" } else { "" },
        main_key
    )
}

fn classify_binding(dispatch: &str, args: &[String]) -> ShortcutCategory {
    match dispatch {
        "toggle-overview" | "lock" | "quit" | "reload" => ShortcutCategory::Desktop,
        "exec" => {
            if args
                .first()
                .is_some_and(|cmd| cmd == "playerctl" || cmd == "gdbus")
            {
                ShortcutCategory::Media
            } else if args.first().is_some_and(|cmd| is_terminal_binary(cmd)) {
                ShortcutCategory::Desktop
            } else {
                ShortcutCategory::Custom
            }
        }
        "close" | "toggle-floating" | "toggle-maximize" | "maximize" | "unmaximize"
        | "minimize" | "restore-minimized" | "resize-master" | "reset-master" | "move-window"
        | "resize-window" => ShortcutCategory::Windows,
        "focus-left" | "focus-right" | "focus-up" | "focus-down" | "focus-next"
        | "focus-previous" | "move-left" | "move-right" | "move-up" | "move-down" => {
            ShortcutCategory::Focus
        }
        "previous-workspace" | "next-workspace" | "last-workspace" | "workspace"
        | "move-to-workspace" => ShortcutCategory::Workspaces,
        "screenshot" => ShortcutCategory::Screenshots,
        _ => ShortcutCategory::Custom,
    }
}

fn describe_binding(dispatch: &str, args: &[String]) -> String {
    match dispatch {
        "toggle-overview" => "Toggle Overview & launcher".into(),
        "lock" => "Lock screen".into(),
        "quit" => "Quit Knave session".into(),
        "reload" => "Reload configuration".into(),
        "close" => "Close focused window".into(),
        "toggle-floating" => "Toggle floating / tiled".into(),
        "toggle-maximize" => "Toggle maximize".into(),
        "maximize" => "Maximize window".into(),
        "unmaximize" => "Restore window size".into(),
        "minimize" => "Minimize window".into(),
        "restore-minimized" => "Restore last minimized window".into(),
        "move-window" => "Move window or swap tile".into(),
        "resize-window" => "Resize window or master split".into(),
        "resize-master" => match args.first().map(String::as_str) {
            Some(delta) if delta.starts_with('-') => format!("Shrink master width ({delta}%)"),
            Some(delta) => format!("Grow master width (+{delta}%)"),
            None => "Resize master split".into(),
        },
        "reset-master" => "Reset master split to default".into(),
        "focus-left" => "Focus window left".into(),
        "focus-right" => "Focus window right".into(),
        "focus-up" => "Focus window up".into(),
        "focus-down" => "Focus window down".into(),
        "focus-next" => "Focus next window".into(),
        "focus-previous" => "Focus previous window".into(),
        "move-left" => "Move window left".into(),
        "move-right" => "Move window right".into(),
        "move-up" => "Move window up".into(),
        "move-down" => "Move window down".into(),
        "previous-workspace" => "Switch to previous workspace".into(),
        "next-workspace" => "Switch to next workspace".into(),
        "last-workspace" => "Return to last active workspace".into(),
        "workspace" => match args.first() {
            Some(ws) => format!("Switch to workspace {ws}"),
            None => "Switch workspace".into(),
        },
        "move-to-workspace" => match args.first() {
            Some(ws) => format!("Move window to workspace {ws}"),
            None => "Move window to workspace".into(),
        },
        "screenshot" => {
            let target = args.first().map(String::as_str).unwrap_or("region");
            let dest = args.get(1).map(String::as_str).unwrap_or("save");
            match dest {
                "clipboard" => format!("Copy {target} screenshot to clipboard"),
                _ => format!("Save {target} screenshot"),
            }
        }
        "exec" => {
            if args.first().map(String::as_str) == Some("gdbus") {
                match args.last().map(String::as_str) {
                    Some("louder") => "Increase volume".into(),
                    Some("quieter") => "Decrease volume".into(),
                    Some("mute") => "Toggle audio mute".into(),
                    Some("microphone") => "Toggle microphone mute".into(),
                    Some("brighter") => "Increase display brightness".into(),
                    Some("dimmer") => "Decrease display brightness".into(),
                    _ => "Adjust system level".into(),
                }
            } else if args.first().map(String::as_str) == Some("playerctl") {
                match args.get(1).map(String::as_str) {
                    Some("play-pause") => "Play / pause media".into(),
                    Some("pause") => "Pause media".into(),
                    Some("next") => "Next media track".into(),
                    Some("previous") => "Previous media track".into(),
                    Some("stop") => "Stop media playback".into(),
                    _ => "Control media playback".into(),
                }
            } else if args.is_empty() {
                "Run command".into()
            } else {
                format!("Run {}", args.join(" "))
            }
        }
        other => other.to_string(),
    }
}

fn default_specs() -> Vec<(&'static str, &'static str, &'static [&'static str])> {
    let mut specs: Vec<(&'static str, &'static str, &'static [&'static str])> = vec![
        ("XF86AudioRaiseVolume", "exec", &["gdbus", "louder"]),
        ("XF86AudioLowerVolume", "exec", &["gdbus", "quieter"]),
        ("XF86AudioMute", "exec", &["gdbus", "mute"]),
        ("XF86AudioMicMute", "exec", &["gdbus", "microphone"]),
        ("XF86MonBrightnessUp", "exec", &["gdbus", "brighter"]),
        ("XF86MonBrightnessDown", "exec", &["gdbus", "dimmer"]),
        ("PRINT", "screenshot", &["region", "save"]),
        ("SHIFT+PRINT", "screenshot", &["output", "save"]),
        ("MOD+PRINT", "screenshot", &["window", "save"]),
        ("CTRL+PRINT", "screenshot", &["region", "clipboard"]),
        ("CTRL+SHIFT+PRINT", "screenshot", &["output", "clipboard"]),
        ("MOD+SHIFT+PRINT", "screenshot", &["window", "clipboard"]),
        ("MOD", "toggle-overview", &[]),
        ("CTRL+ALT+L", "lock", &[]),
        ("MOD+BUTTON_LEFT", "move-window", &["pointer"]),
        ("MOD+BUTTON_RIGHT", "resize-window", &["pointer"]),
        ("MOD+RETURN", "exec", &["kitty"]),
        ("MOD+Q", "close", &[]),
        ("MOD+V", "toggle-floating", &[]),
        ("MOD+F", "toggle-maximize", &[]),
        ("MOD+CTRL+LEFT", "resize-master", &["-5"]),
        ("MOD+CTRL+RIGHT", "resize-master", &["5"]),
        ("MOD+CTRL+R", "reset-master", &[]),
        ("XF86AudioPlay", "exec", &["playerctl", "play-pause"]),
        ("XF86AudioPause", "exec", &["playerctl", "pause"]),
        ("XF86AudioNext", "exec", &["playerctl", "next"]),
        ("XF86AudioPrev", "exec", &["playerctl", "previous"]),
        ("XF86AudioStop", "exec", &["playerctl", "stop"]),
        ("MOD+M", "minimize", &[]),
        ("MOD+SHIFT+M", "restore-minimized", &[]),
        ("MOD+SHIFT+H", "move-left", &[]),
        ("MOD+SHIFT+J", "move-down", &[]),
        ("MOD+SHIFT+K", "move-up", &[]),
        ("MOD+SHIFT+L", "move-right", &[]),
        ("MOD+H", "focus-left", &[]),
        ("MOD+L", "focus-right", &[]),
        ("MOD+K", "focus-up", &[]),
        ("MOD+J", "focus-down", &[]),
        ("MOD+TAB", "focus-next", &[]),
        ("MOD+SHIFT+TAB", "focus-previous", &[]),
        ("MOD+LEFT", "previous-workspace", &[]),
        ("MOD+GRAVE", "last-workspace", &[]),
        ("MOD+RIGHT", "next-workspace", &[]),
    ];
    for (raw, args) in [
        ("MOD+1", &["1"][..]),
        ("MOD+2", &["2"][..]),
        ("MOD+3", &["3"][..]),
        ("MOD+4", &["4"][..]),
        ("MOD+5", &["5"][..]),
        ("MOD+6", &["6"][..]),
        ("MOD+7", &["7"][..]),
        ("MOD+8", &["8"][..]),
        ("MOD+9", &["9"][..]),
        ("MOD+0", &["10"][..]),
    ] {
        specs.push((raw, "workspace", args));
    }
    for (raw, args) in [
        ("MOD+SHIFT+1", &["1"][..]),
        ("MOD+SHIFT+2", &["2"][..]),
        ("MOD+SHIFT+3", &["3"][..]),
        ("MOD+SHIFT+4", &["4"][..]),
        ("MOD+SHIFT+5", &["5"][..]),
        ("MOD+SHIFT+6", &["6"][..]),
        ("MOD+SHIFT+7", &["7"][..]),
        ("MOD+SHIFT+8", &["8"][..]),
        ("MOD+SHIFT+9", &["9"][..]),
        ("MOD+SHIFT+0", &["10"][..]),
    ] {
        specs.push((raw, "move-to-workspace", args));
    }
    specs
}

#[cfg(test)]
mod tests {
    use super::*;
    use knave_config::CompositorBinding;

    #[test]
    fn parses_live_keybinds_json_payload() {
        let json = r#"{
            "type": "keybinds",
            "payload": {
                "modkey": "Alt",
                "bindings": [
                    {
                        "raw_keys": "MOD",
                        "keys": "Alt",
                        "dispatch": "toggle-overview",
                        "args": [],
                        "custom": false
                    },
                    {
                        "raw_keys": "MOD+RETURN",
                        "keys": "Alt+Return",
                        "dispatch": "exec",
                        "args": ["foot"],
                        "custom": true
                    }
                ]
            }
        }"#;
        let catalog = ShortcutsCatalog::from_live_json(json).unwrap();
        assert!(catalog.from_live_compositor);
        assert_eq!(catalog.modkey, "Alt");
        assert_eq!(
            catalog.keys_for("toggle-overview", &[]),
            Some(("Alt", false))
        );
        assert_eq!(
            catalog.terminal_shortcut(),
            Some(("Alt+Return", "Launch terminal (foot)".into(), true))
        );
    }

    #[test]
    fn fallback_config_resolves_alt_modkey_and_custom_overrides() {
        let mut config = Config::default();
        config.compositor.modkey = "Alt".into();
        config.compositor.bind = vec![
            CompositorBinding {
                keys: "MOD+RETURN".into(),
                dispatch: "exec".into(),
                args: vec!["alacritty".into()],
            },
            CompositorBinding {
                keys: "CTRL+SPACE".into(),
                dispatch: "exec".into(),
                args: vec!["fuzzel".into()],
            },
        ];

        let catalog = ShortcutsCatalog::from_config(&config);
        assert!(!catalog.from_live_compositor);
        assert_eq!(catalog.modkey, "Alt");
        assert_eq!(
            catalog.keys_for("toggle-overview", &[]),
            Some(("Alt", false))
        );
        assert_eq!(
            catalog.keys_for("toggle-floating", &[]),
            Some(("Alt+V", false))
        );
        assert_eq!(
            catalog.terminal_shortcut(),
            Some(("Alt+Return", "Launch terminal (alacritty)".into(), true))
        );
        let all = catalog.all_groups();
        let custom_group = all
            .iter()
            .find(|group| group.title == "Custom Shortcuts")
            .unwrap();
        assert!(
            custom_group
                .rows
                .iter()
                .any(|row| row.keys == "Ctrl+Space" && row.custom)
        );
    }
}
