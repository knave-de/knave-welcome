mod app;
mod assets;
mod config;
mod live;
mod pages;
mod shortcuts;
mod state;
mod theme;

use std::{process::ExitCode, sync::Arc};

use knave_app::WindowOptions;

use crate::{app::WelcomeApp, config::ConfigStore, theme::DesktopTheme};

pub const DISPLAY_VERSION: &str = env!("KNAVE_DISPLAY_VERSION");

const USAGE: &str = "\
usage: knave-welcome [--first-login] [--version] [--help]

options:
  --first-login   Show the guide only if it has not been completed yet
  -V, --version   Print version and exit
  -h, --help      Print help and exit";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CliAction {
    Run { first_login: bool },
    PrintVersion,
    PrintHelp,
}

fn parse_args(args: &[String]) -> Result<CliAction, String> {
    let mut first_login = false;
    for arg in args {
        match arg.as_str() {
            "--first-login" => first_login = true,
            "-V" | "--version" => return Ok(CliAction::PrintVersion),
            "-h" | "--help" => return Ok(CliAction::PrintHelp),
            other => return Err(format!("unknown argument: {other}\n{USAGE}")),
        }
    }
    Ok(CliAction::Run { first_login })
}

fn run(args: &[String]) -> Result<ExitCode, String> {
    match parse_args(args)? {
        CliAction::PrintVersion => {
            println!("knave-welcome {DISPLAY_VERSION}");
            return Ok(ExitCode::SUCCESS);
        }
        CliAction::PrintHelp => {
            println!("{USAGE}");
            return Ok(ExitCode::SUCCESS);
        }
        CliAction::Run { first_login } => {
            let marker = if first_login {
                let path = state::seen_marker_path()?;
                if state::is_seen(&path) {
                    return Ok(ExitCode::SUCCESS);
                }
                Some(path)
            } else {
                None
            };

            let app = WelcomeApp::new(first_login, marker, ConfigStore::Default, true)
                .map_err(|error| error.to_string())?;

            let mut options = WindowOptions::new("Knave Welcome", [880.0, 620.0])
                .min_size([680.0, 500.0])
                .app_id("de.knave.Welcome")
                .theme_provider(Arc::new(DesktopTheme));
            if let Some(icon) = assets::window_icon(app.is_light_theme()) {
                options = options.icon(icon);
            }
            knave_app::run_with_options(options, app).map_err(|error| error.to_string())?;
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("knave-welcome: {error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_parses_flags_and_rejects_unknown_options() {
        assert_eq!(
            parse_args(&[]).unwrap(),
            CliAction::Run { first_login: false }
        );
        assert_eq!(
            parse_args(&["--first-login".into()]).unwrap(),
            CliAction::Run { first_login: true }
        );
        assert_eq!(
            parse_args(&["--version".into()]).unwrap(),
            CliAction::PrintVersion
        );
        assert_eq!(parse_args(&["-V".into()]).unwrap(), CliAction::PrintVersion);
        assert_eq!(
            parse_args(&["--help".into()]).unwrap(),
            CliAction::PrintHelp
        );
        assert!(parse_args(&["--bogus".into()]).is_err());
    }
}
