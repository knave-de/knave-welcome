# Knave Welcome

**knave-welcome** is the lightweight first-login guide and desktop shortcut reference for the [Knave Desktop Environment](https://github.com/knave-de/knave). It installs as both an XDG autostart guide (`knave-welcome --first-login`) and a normal launcher application (**Knave Welcome**, `de.knave.Welcome`) you can reopen anytime from Overview.

## Pages

1. **Welcome** — Overview of Knave and what the short guide covers.
2. **Desktop navigation** — Overview launcher, workspaces, status bar position, configured touchpad gestures, and live practice checks.
3. **Window management & shortcuts** — Interactive tiling playground with a draggable divider, floating and maximized windows, and an expandable list of configured shortcuts.
4. **Optional customisation** — Instant-apply theme mode, contrast, color accent, and primary modifier (`Super` / `Alt`), plus a scoped **Reset to defaults** control and link to **Knave Settings**.
5. **Help & resources** — Links to Getting Started, Keyboard Shortcuts, Configuration Guide, and GitHub.

## Build and install

Requires Rust edition 2024, Linux with Wayland or X11, and a working wgpu adapter.

```sh
cargo build --release --locked
./scripts/install.sh --user
```

Or install system-wide (defaults to `PREFIX=/usr/local`, `SYSCONFDIR=/etc`):

```sh
./scripts/install.sh --system
```

Both `./scripts/install.sh` and precompiled release `install.sh` honor `XDG_BIN_HOME`, `XDG_DATA_HOME`, and `XDG_CONFIG_HOME` for `--user` installs (or `PREFIX` and `SYSCONFDIR` for `--system` installs).

## Release channels

Pre-compiled `linux-x86_64` binaries are published through GitHub Releases (never crates.io):

- **Nightly** (`0.0.1-nightly.<YYYYMMDD>.<run_number>`): scheduled every 6 hours on new commits and manually dispatchable; publishes GitHub Pre-releases.
- **Stable** (`vX.Y.Z`): manual tag release; CI requires crates.io releases for `knave-ui`/`knave-app` and immutable `vX.Y.Z` Git tags (or crates.io releases) for internal `knave-*` libraries.

## License

MIT — see [LICENSE](LICENSE).
