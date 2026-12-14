use std::{
    env,
    ffi::OsStr,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

const STATE_DIR: &str = "knave";
const SEEN_FILE: &str = "welcome-seen";

pub fn seen_marker_path() -> Result<PathBuf, String> {
    seen_marker_path_from(
        env::var_os("XDG_STATE_HOME").as_deref(),
        env::var_os("HOME").as_deref(),
    )
}

fn seen_marker_path_from(
    xdg_state_home: Option<&OsStr>,
    home: Option<&OsStr>,
) -> Result<PathBuf, String> {
    let state_base = xdg_state_home
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            home.filter(|value| !value.is_empty())
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .map(|path| path.join(".local/state"))
        })
        .ok_or_else(|| "neither XDG_STATE_HOME nor HOME is an absolute path".to_string())?;
    Ok(state_base.join(STATE_DIR).join(SEEN_FILE))
}

pub fn is_seen(path: &Path) -> bool {
    path.exists()
}

pub fn mark_seen(path: &Path) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    temp.write_all(b"seen\n")?;
    temp.as_file().sync_all()?;
    temp.persist(path).map_err(|error| error.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_absolute_xdg_state_home() {
        let path = seen_marker_path_from(
            Some(OsStr::new("/tmp/custom-state")),
            Some(OsStr::new("/home/tester")),
        )
        .unwrap();
        assert_eq!(path, PathBuf::from("/tmp/custom-state/knave/welcome-seen"));
    }

    #[test]
    fn falls_back_to_home_when_xdg_state_home_is_relative_or_empty() {
        for xdg in [None, Some(OsStr::new("")), Some(OsStr::new("relative/dir"))] {
            let path = seen_marker_path_from(xdg, Some(OsStr::new("/home/tester"))).unwrap();
            assert_eq!(
                path,
                PathBuf::from("/home/tester/.local/state/knave/welcome-seen")
            );
        }
    }

    #[test]
    fn errors_when_no_absolute_base_exists() {
        assert!(seen_marker_path_from(None, None).is_err());
        assert!(seen_marker_path_from(Some(OsStr::new("rel")), Some(OsStr::new("rel"))).is_err());
    }

    #[test]
    fn mark_seen_creates_parent_dirs_and_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let marker = dir.path().join("nested/knave/welcome-seen");
        assert!(!is_seen(&marker));
        mark_seen(&marker).unwrap();
        assert!(is_seen(&marker));
        mark_seen(&marker).unwrap();
        assert!(is_seen(&marker));
    }
}
