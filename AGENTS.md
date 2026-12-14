# Knave Welcome Agent Instructions

Knave Welcome is the lightweight first-login guide and shortcut reference for the Knave Desktop Environment (`de.knave.Welcome`). Keep changes focused on this repository and respect XDG Base Directory paths everywhere.

## Startup and investigation

Before editing:

1. Read this file and relevant project documentation.
2. Inspect repository status and preserve unrelated user changes.
3. Inspect the full owning module and its callers before making edits.
4. Keep configuration writes strictly scoped to the welcome window's four settings (`appearance.theme.mode`, `appearance.theme.contrast`, `appearance.theme.chroma`, `compositor.modkey`) using atomic layered XDG writes.

## Product and implementation guidance

- Keep the guide lightweight: no terminal CLI commands or configuration file paths in user-facing pages.
- Respect `XDG_STATE_HOME`, `XDG_CONFIG_HOME`, `XDG_CONFIG_DIRS`, `XDG_DATA_HOME`, `XDG_BIN_HOME`, and `KNAVE_CONFIG`; never hardcode `~/.config` or `~/.local/state`.
- Clean up background watchers (`knave watch`) deterministically on window close or exit.
- Keep **Reset to defaults** scoped strictly to the four welcome customisation settings.

## Git and GitHub workflow

- Use Conventional Commits and verify `git var GIT_AUTHOR_IDENT` / `git var GIT_COMMITTER_IDENT` before committing.
- Never add assistant attribution trailers.
- Do not push or merge without explicit user authorization.

## Verification

- Run `python3 scripts/check-dependencies.py --channel ci`, `python3 -m unittest scripts/test_check_dependencies.py`, `cargo fmt --all -- --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, and `cargo build --release --locked`.
- Inspect `git diff --check` before committing.
