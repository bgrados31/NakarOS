//! Persistent Store state: settings, last used, job history, and interruption detection.
use crate::model::{ActiveOperation, StateJob, StoreSettings, now_secs, state_dir, write_atomic};
use rustix::fs::{FlockOperation, flock};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

const MAX_HISTORY: usize = 30;
pub const DAYS_UNUSED: i64 = 30;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskState {
    #[serde(default)]
    pub settings: StoreSettings,
    #[serde(default)]
    pub last_usage: HashMap<String, i64>,
    #[serde(default)]
    pub installed_in: HashMap<String, i64>,
    #[serde(default)]
    pub history: Vec<StateJob>,
}

pub fn state_path() -> PathBuf {
    state_dir().join("state.json")
}

pub fn active_operation_path() -> PathBuf {
    state_dir().join("operation-active.json")
}

pub fn load() -> DiskState {
    let p = state_path();
    fs::read_to_string(&p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save(st: &DiskState) {
    if let Ok(bytes) = serde_json::to_vec_pretty(st) {
        let _ = write_atomic(&state_path(), &bytes);
    }
}

/// Reads, updates, and saves in one go. The window and queue write the same file: they take turns.
fn change<T>(f: impl FnOnce(&mut DiskState) -> T) -> T {
    let _ = fs::create_dir_all(state_dir());
    let turn = fs::File::create(state_dir().join("state.lock")).ok();
    if let Some(t) = &turn {
        let _ = flock(t, FlockOperation::LockExclusive);
    }
    let mut st = load();
    let r = f(&mut st);
    save(&st);
    r
}

pub fn register_usage(id: &str) {
    change(|st| st.last_usage.insert(id.into(), now_secs()));
}

pub fn register_installation(id: &str) {
    change(|st| {
        st.installed_in.entry(id.into()).or_insert_with(now_secs);
    });
}

pub fn register_check() {
    change(|st| st.settings.last_check = now_secs());
}

pub fn save_settings(auto_update: Option<bool>, verify_daily: Option<bool>) -> StoreSettings {
    change(|st| {
        if let Some(v) = auto_update {
            st.settings.auto_update = v;
        }
        if let Some(v) = verify_daily {
            st.settings.verify_daily = v;
        }
        st.settings.clone()
    })
}

pub fn add_history(job: StateJob) {
    change(|st| {
        st.history.retain(|t| t.job_id != job.job_id);
        st.history.insert(0, job);
        st.history.truncate(MAX_HISTORY);
    });
}

pub fn clean_history() {
    change(|st| st.history.clear());
}

pub fn save_active_operation(op: &ActiveOperation) {
    if let Ok(bytes) = serde_json::to_vec_pretty(op) {
        let _ = write_atomic(&active_operation_path(), &bytes);
    }
}

pub fn delete_active_operation() {
    let _ = fs::remove_file(active_operation_path());
}

fn pid_alive(pid: u32) -> bool {
    pid > 0 && Path::new(&format!("/proc/{pid}")).exists()
}

/// Detects whether a previous operation was left half-done because the manager closed or power failed.
pub fn detect_interrupted_operation() -> Option<ActiveOperation> {
    let p = active_operation_path();
    let txt = fs::read_to_string(&p).ok()?;
    let op: ActiveOperation = serde_json::from_str(&txt).ok()?;
    if pid_alive(op.pid) { None } else { Some(op) }
}

/// Estimates whether a program has gone unused for a long time (only from real data, never invented).
pub fn evaluate_unused(last_usage: i64, installed_in: i64, now: i64) -> (bool, Option<i64>) {
    if last_usage > 0 {
        let days = (now - last_usage).max(0) / 86_400;
        (days >= DAYS_UNUSED, Some(days))
    } else if installed_in > 0 {
        let days = (now - installed_in).max(0) / 86_400;
        (days >= DAYS_UNUSED, Some(days))
    } else {
        (false, None)
    }
}
