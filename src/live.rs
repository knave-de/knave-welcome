use std::{
    io::{BufRead, BufReader, Read},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
};

use knave_app::WakeHandle;
use serde::Deserialize;

const MAX_SNAPSHOT_LINE_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct WorkspaceFrame {
    pub workspace: u32,
    pub active: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct WindowFrame {
    pub pid: Option<u32>,
    #[serde(default)]
    pub app_id: String,
    #[serde(default)]
    pub floating: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct SnapshotFrame {
    #[serde(default)]
    pub overview_visible: bool,
    #[serde(default)]
    pub workspaces: Vec<WorkspaceFrame>,
    #[serde(default)]
    pub windows: Vec<WindowFrame>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LiveChecklist {
    pub connected: bool,
    pub tried_overview: bool,
    pub tried_workspace_switch: bool,
    pub tried_toggle_floating: bool,
    initial_workspace: Option<u32>,
    initial_floating: Option<bool>,
}

impl LiveChecklist {
    pub fn observe_snapshot(
        &mut self,
        snapshot: &SnapshotFrame,
        own_pid: u32,
        own_app_id: &str,
    ) -> bool {
        let prev = (
            self.connected,
            self.tried_overview,
            self.tried_workspace_switch,
            self.tried_toggle_floating,
        );
        self.connected = true;
        if snapshot.overview_visible {
            self.tried_overview = true;
        }
        if let Some(active) = snapshot
            .workspaces
            .iter()
            .find(|ws| ws.active)
            .map(|ws| ws.workspace)
        {
            match self.initial_workspace {
                None => self.initial_workspace = Some(active),
                Some(initial) if initial != active => self.tried_workspace_switch = true,
                Some(_) => {}
            }
        }
        if let Some(window) = snapshot.windows.iter().find(|win| {
            win.pid == Some(own_pid) || (!own_app_id.is_empty() && win.app_id == own_app_id)
        }) {
            match self.initial_floating {
                None => self.initial_floating = Some(window.floating),
                Some(initial) if initial != window.floating => self.tried_toggle_floating = true,
                Some(_) => {}
            }
        }
        let next = (
            self.connected,
            self.tried_overview,
            self.tried_workspace_switch,
            self.tried_toggle_floating,
        );
        prev != next
    }
}

pub struct LiveWatcher {
    checklist: Arc<Mutex<LiveChecklist>>,
    stopped: Arc<AtomicBool>,
    child: Arc<Mutex<Option<Child>>>,
    thread: Option<JoinHandle<()>>,
}

impl LiveWatcher {
    pub fn start(wake: WakeHandle, own_pid: u32, own_app_id: &'static str) -> Option<Self> {
        let mut child = Command::new("knave")
            .arg("watch")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let stdout = child.stdout.take()?;

        let checklist = Arc::new(Mutex::new(LiveChecklist::default()));
        let stopped = Arc::new(AtomicBool::new(false));
        let child_slot = Arc::new(Mutex::new(Some(child)));

        let checklist_ref = checklist.clone();
        let stopped_ref = stopped.clone();
        let child_ref = child_slot.clone();

        let thread = thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            while !stopped_ref.load(Ordering::Acquire) {
                line.clear();
                let mut limited = (&mut reader).take(MAX_SNAPSHOT_LINE_BYTES + 1);
                let Ok(bytes) = limited.read_line(&mut line) else {
                    break;
                };
                if bytes == 0 || bytes as u64 > MAX_SNAPSHOT_LINE_BYTES || !line.ends_with('\n') {
                    break;
                }
                let Ok(snapshot) = serde_json::from_str::<SnapshotFrame>(&line) else {
                    continue;
                };
                let changed = checklist_ref
                    .lock()
                    .map(|mut state| state.observe_snapshot(&snapshot, own_pid, own_app_id))
                    .unwrap_or(false);
                if changed && !stopped_ref.load(Ordering::Acquire) && !wake.wake() {
                    break;
                }
            }
            if let Ok(mut slot) = child_ref.lock()
                && let Some(mut process) = slot.take()
            {
                let _ = process.kill();
                let _ = process.wait();
            }
        });

        Some(Self {
            checklist,
            stopped,
            child: child_slot,
            thread: Some(thread),
        })
    }

    pub fn snapshot(&self) -> LiveChecklist {
        self.checklist
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    pub fn stop(&mut self) {
        self.stopped.store(true, Ordering::Release);
        if let Ok(mut slot) = self.child.lock()
            && let Some(mut process) = slot.take()
        {
            let _ = process.kill();
            let _ = process.wait();
        }
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for LiveWatcher {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(overview: bool, active_ws: u32, own_floating: Option<bool>) -> SnapshotFrame {
        SnapshotFrame {
            overview_visible: overview,
            workspaces: vec![
                WorkspaceFrame {
                    workspace: 1,
                    active: active_ws == 1,
                },
                WorkspaceFrame {
                    workspace: 2,
                    active: active_ws == 2,
                },
            ],
            windows: own_floating
                .map(|floating| {
                    vec![WindowFrame {
                        pid: Some(4242),
                        app_id: "de.knave.Welcome".into(),
                        floating,
                    }]
                })
                .unwrap_or_default(),
        }
    }

    #[test]
    fn checklist_records_live_interactions_without_false_positives() {
        let mut checklist = LiveChecklist::default();

        // Initial snapshot marks connected without marking any interactive action done.
        assert!(checklist.observe_snapshot(&snap(false, 1, Some(false)), 4242, "de.knave.Welcome"));
        assert!(checklist.connected);
        assert!(!checklist.tried_overview);
        assert!(!checklist.tried_workspace_switch);
        assert!(!checklist.tried_toggle_floating);

        // Identical snapshot produces no state change.
        assert!(!checklist.observe_snapshot(
            &snap(false, 1, Some(false)),
            4242,
            "de.knave.Welcome"
        ));

        // Opening Overview marks overview completed, even after closing again.
        assert!(checklist.observe_snapshot(&snap(true, 1, Some(false)), 4242, "de.knave.Welcome"));
        assert!(checklist.tried_overview);
        assert!(!checklist.observe_snapshot(
            &snap(false, 1, Some(false)),
            4242,
            "de.knave.Welcome"
        ));
        assert!(checklist.tried_overview);

        // Switching workspace completes workspace check.
        assert!(checklist.observe_snapshot(&snap(false, 2, Some(false)), 4242, "de.knave.Welcome"));
        assert!(checklist.tried_workspace_switch);

        // Toggling floating completes floating check (matching by app_id when pid differs).
        let by_app_id = SnapshotFrame {
            overview_visible: false,
            workspaces: vec![WorkspaceFrame {
                workspace: 2,
                active: true,
            }],
            windows: vec![WindowFrame {
                pid: Some(9999),
                app_id: "de.knave.Welcome".into(),
                floating: true,
            }],
        };
        assert!(checklist.observe_snapshot(&by_app_id, 4242, "de.knave.Welcome"));
        assert!(checklist.tried_toggle_floating);
    }
}
