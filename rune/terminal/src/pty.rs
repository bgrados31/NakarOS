//! Pseudo-terminal spawning, I/O, and resizing for Terminal panes.
#![allow(unsafe_code)]

use std::{
    ffi::CString,
    fs::File,
    io::{Read, Write},
    os::fd::{AsRawFd, FromRawFd, OwnedFd},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

pub struct Pty {
    pid: libc::pid_t,
    master: Arc<Mutex<Option<File>>>,
    alive: Arc<AtomicBool>,
}

/// Shell command and environment matching apps/terminal/shell.qml and Pane.qml.
pub struct Launch {
    pub folder: PathBuf,
    pub argv: Vec<String>,
    pub env: Vec<(String, String)>,
    pub unset: Vec<String>,
    pub initial_command: Option<String>,
}

pub fn build_launch(folder: &str, order_json: Option<&str>, prefs_hello: bool, prefs_help: bool, first_pane: bool) -> Launch {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/".into());
    let dir = if !folder.is_empty() && Path::new(folder).is_dir() {
        PathBuf::from(folder)
    } else if Path::new(&home).is_dir() {
        PathBuf::from(&home)
    } else {
        PathBuf::from("/")
    };
    let shell = std::env::var("SHELL").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "bash".into()); // untranslated
    let shell_name = Path::new(&shell).file_name().and_then(|n| n.to_str()).unwrap_or("bash"); // untranslated
    let rc = find_start_bash();
    let bash_argv: Vec<String> = if shell_name == "bash" && let Some(rc_path) = rc {
        vec![shell.clone(), "--rcfile".into(), rc_path] // untranslated
    } else {
        vec![shell.clone()]
    };

    let order = order_json.and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok());
    let mut initial_command = None;
    let is_run_or_line = order.as_ref().is_some_and(|o| o["run"].is_array() || o["line"].is_string());
    let argv: Vec<String> = match order.as_ref() {
        Some(o) if o["run"].is_array() => {
            let list: Vec<String> = o["run"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_owned)).collect();
            if !list.is_empty() { initial_command = Some(list.join(" ")); }
            list
        }
        Some(o) if o["line"].is_string() => {
            let line = o["line"].as_str().unwrap_or("").to_owned();
            // untranslated: from here
            let mut v = vec!["bash".into(), "-c".into(), "eval \"$1\"; shift; exec \"$@\"".into(), "bash".into(), line];
            // untranslated: to here
            v.extend(bash_argv);
            v
        }
        _ => bash_argv,
    };

    // untranslated: from here
    let mut unset: Vec<String> = ["KB_LAYOUT_DIR", "COLORSCHEMES_DIR", "NAKAR_FILE", "NAKAR_WITH", "NAKAR_ORDER", "QT_IMAGEIO_MAXALLOC", "BLE_VERSION", "NAKAR_LEAN"]
        .into_iter().map(str::to_owned).collect();
    if let Ok(lean) = std::env::var("NAKAR_LEAN") {
        for name in lean.split(',').filter(|v| !v.is_empty()) { unset.push(name.to_owned()); }
    }
    let bin = std::env::var("NAKAR_BIN").unwrap_or_else(|_| "nakar".into());
    let mut env = vec![
        ("TERM".into(), "xterm-256color".into()),
        ("TERM_PROGRAM".into(), "NakarOS".into()),
        ("COLORTERM".into(), "truecolor".into()),
        ("NAKAR_BIN".into(), bin),
    ];
    if !is_run_or_line && prefs_hello && first_pane {
        env.push(("NAKAR_HELLO".into(), "1".into()));
    }
    if !prefs_help {
        env.push(("NAKAR_BLESH".into(), String::new()));
    }
    // untranslated: to here

    Launch { folder: dir, argv, env, unset, initial_command }
}

fn find_start_bash() -> Option<String> {
    let candidates = [
        nakar_kit::theme::data().join("apps/terminal/shell/start.bash"),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../apps/terminal/shell/start.bash"),
    ];
    candidates.into_iter().find(|p| p.is_file()).map(|p| p.to_string_lossy().into_owned())
}

impl Pty {
    pub fn spawn(
        launch: Launch,
        rows: u16,
        cols: u16,
        px_w: u16,
        px_h: u16,
        mut on_bytes: impl FnMut(Vec<u8>) + Send + 'static,
        mut on_exit: impl FnMut() + Send + 'static,
    ) -> std::io::Result<Pty> {
        let mut master_fd: libc::c_int = -1;
        let mut slave_fd: libc::c_int = -1;
        let ws = libc::winsize { ws_row: rows.max(1), ws_col: cols.max(1), ws_xpixel: px_w, ws_ypixel: px_h };
        // SAFETY: valid pointers for openpty output fds and initial winsize
        let rc = unsafe { libc::openpty(&mut master_fd, &mut slave_fd, std::ptr::null_mut(), std::ptr::null_mut(), &ws as *const _ as *mut _) };
        if rc != 0 { return Err(std::io::Error::last_os_error()); }
        // SAFETY: openpty returned fresh valid owned fds
        let master_owned = unsafe { OwnedFd::from_raw_fd(master_fd) };
        let slave_owned = unsafe { OwnedFd::from_raw_fd(slave_fd) };

        // Prepare exec arguments and environment before fork (no allocations in child)
        let prog = CString::new(launch.argv.first().map_or("bash", String::as_str)).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;
        let argv_c: Vec<CString> = launch.argv.iter().filter_map(|a| CString::new(a.as_str()).ok()).collect();
        let mut argv_p: Vec<*const libc::c_char> = argv_c.iter().map(|s| s.as_ptr()).collect();
        argv_p.push(std::ptr::null());

        let mut env_map: Vec<(String, String)> = std::env::vars()
            .filter(|(k, _)| !launch.unset.iter().any(|u| u == k))
            .collect();
        for (k, v) in launch.env {
            if let Some(slot) = env_map.iter_mut().find(|(ek, _)| ek == &k) {
                slot.1 = v;
            } else {
                env_map.push((k, v));
            }
        }
        let env_c: Vec<CString> = env_map.iter().filter_map(|(k, v)| CString::new(format!("{k}={v}")).ok()).collect();
        let mut env_p: Vec<*const libc::c_char> = env_c.iter().map(|s| s.as_ptr()).collect();
        env_p.push(std::ptr::null());
        let cwd_c = CString::new(launch.folder.to_string_lossy().as_bytes()).unwrap_or_else(|_| CString::new("/").unwrap());

        let master_raw = master_owned.as_raw_fd();
        let slave_raw = slave_owned.as_raw_fd();

        // SAFETY: child only runs async-signal-safe syscalls before execvpe
        let pid = unsafe { libc::fork() };
        if pid < 0 { return Err(std::io::Error::last_os_error()); }
        if pid == 0 {
            unsafe {
                libc::close(master_raw);
                libc::setsid();
                libc::ioctl(slave_raw, libc::TIOCSCTTY as _, 0);
                libc::dup2(slave_raw, 0);
                libc::dup2(slave_raw, 1);
                libc::dup2(slave_raw, 2);
                if slave_raw > 2 { libc::close(slave_raw); }
                libc::chdir(cwd_c.as_ptr());
                // Reset signal handlers inherited from parent
                libc::signal(libc::SIGINT, libc::SIG_DFL);
                libc::signal(libc::SIGQUIT, libc::SIG_DFL);
                libc::signal(libc::SIGPIPE, libc::SIG_DFL);
                libc::signal(libc::SIGTSTP, libc::SIG_DFL);
                libc::signal(libc::SIGTTIN, libc::SIG_DFL);
                libc::signal(libc::SIGTTOU, libc::SIG_DFL);
                libc::execvpe(prog.as_ptr(), argv_p.as_ptr(), env_p.as_ptr());
                libc::_exit(127);
            }
        }
        drop(slave_owned);

        let master_file = File::from(master_owned);
        let mut reader = master_file.try_clone()?;
        // Set CLOEXEC on master so spawned grandchildren never leak it
        // SAFETY: valid fd
        unsafe {
            let flags = libc::fcntl(master_file.as_raw_fd(), libc::F_GETFD);
            if flags >= 0 { libc::fcntl(master_file.as_raw_fd(), libc::F_SETFD, flags | libc::FD_CLOEXEC); }
            let rflags = libc::fcntl(reader.as_raw_fd(), libc::F_GETFD);
            if rflags >= 0 { libc::fcntl(reader.as_raw_fd(), libc::F_SETFD, rflags | libc::FD_CLOEXEC); }
        }

        let alive = Arc::new(AtomicBool::new(true));
        let alive_r = alive.clone();
        thread::spawn(move || {
            let mut buf = vec![0u8; 65536];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => on_bytes(buf[..n].to_vec()),
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                }
            }
            let mut status: libc::c_int = 0;
            // SAFETY: reaps our direct child
            unsafe { libc::waitpid(pid, &mut status, 0) };
            alive_r.store(false, Ordering::Release);
            on_exit();
        });

        Ok(Pty { pid, master: Arc::new(Mutex::new(Some(master_file))), alive })
    }

    pub fn write(&self, data: &[u8]) {
        if data.is_empty() { return; }
        if let Ok(mut guard) = self.master.lock() && let Some(file) = guard.as_mut() {
            let _ = file.write_all(data);
            let _ = file.flush();
        }
    }

    pub fn resize(&self, rows: u16, cols: u16, px_w: u16, px_h: u16) {
        if let Ok(guard) = self.master.lock() && let Some(file) = guard.as_ref() {
            let ws = libc::winsize { ws_row: rows.max(1), ws_col: cols.max(1), ws_xpixel: px_w, ws_ypixel: px_h };
            // SAFETY: valid master pty fd and winsize pointer
            unsafe { libc::ioctl(file.as_raw_fd(), libc::TIOCSWINSZ as _, &ws) };
        }
    }

    /// Returns the active foreground command when a child process group differs from the shell.
    pub fn foreground_command(&self) -> Option<String> {
        let pgrp = {
            let guard = self.master.lock().ok()?;
            let file = guard.as_ref()?;
            // SAFETY: valid master pty fd
            unsafe { libc::tcgetpgrp(file.as_raw_fd()) }
        };
        if pgrp <= 0 || pgrp == self.pid { return None; }
        let raw = std::fs::read(format!("/proc/{pgrp}/cmdline")).ok()?;
        let text = raw.split(|b| *b == 0)
            .filter(|s| !s.is_empty())
            .map(|s| String::from_utf8_lossy(s).into_owned())
            .collect::<Vec<_>>()
            .join(" ");
        (!text.is_empty()).then_some(text)
    }
}

impl Drop for Pty {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.master.lock() {
            guard.take();
        }
        if self.alive.load(Ordering::Acquire) {
            // SAFETY: signal our own child process session leader to hang up cleanly
            unsafe { libc::kill(self.pid, libc::SIGHUP) };
        }
    }
}
