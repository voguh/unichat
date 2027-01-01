/*!******************************************************************************
 * Copyright (c) 2027 Voguh
 *
 * This program and the accompanying materials are made
 * available under the terms of the Eclipse Public License 2.0
 * which is available at https://www.eclipse.org/legal/epl-2.0/
 *
 * SPDX-License-Identifier: EPL-2.0
 ******************************************************************************/

use std::collections::VecDeque;
use std::env;
use std::fs;
use std::io;
use std::io::BufRead;
use std::io::BufReader;
use std::io::Write;
use std::process::ChildStderr;
use std::process::Command;
use std::process::ExitStatus;
use std::process::Stdio;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::crash::report::read_app_log_tail;
use crate::crash::report::write_report;
use crate::utils::is_dev;

/* ========================================================================== */

pub const RESTART_EXIT_CODE: i32 = 75;

const SUPERVISED_ARG: &str = "--supervised";
const TAIL_LINES: usize = 200;
const STDERR_DRAIN_TIMEOUT: Duration = Duration::from_millis(500);

/* ========================================================================== */

pub fn is_supervised() -> bool {
    return env::args_os().any(|arg| arg == SUPERVISED_ARG);
}

/* ========================================================================== */

fn forward_stderr(stderr: ChildStderr, tail: &Mutex<VecDeque<String>>) {
    let mut reader = BufReader::new(stderr);
    let mut line: Vec<u8> = Vec::new();
    while reader.read_until(b'\n', &mut line).is_ok_and(|read| read > 0) {
        // There is no console to write to on Windows release builds.
        let _ = io::stderr().write_all(&line);

        let mut guard = tail.lock().expect("Supervisor stderr tail lock poisoned");
        guard.push_back(String::from_utf8_lossy(&line).into_owned());
        if guard.len() > TAIL_LINES {
            guard.pop_front();
        }

        line.clear();
    }
}

fn is_crash(status: ExitStatus) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;

        // SIGHUP, SIGINT and SIGTERM mean the app was closed on purpose.
        if matches!(status.signal(), Some(1 | 2 | 15)) {
            return false;
        }
    }

    // 1: startup error, already shown to the user. 101: main thread panic, already logged by the hook.
    return !matches!(status.code(), Some(0 | 1 | 101));
}

pub fn supervise() -> Option<i32> {
    // `tauri dev` only kills the parent, and on macOS the process launched by Finder must be the app itself.
    if is_dev() || cfg!(target_os = "macos") || is_supervised() {
        return None;
    }

    let executable = env::current_exe().ok()?;
    // Without it the kernel holds the window open until it dumps the ~70 GB mapped by the webview.
    if cfg!(target_os = "linux") {
        let _ = fs::write("/proc/self/coredump_filter", "0x32");
    }

    loop {
        let mut command = Command::new(&executable);
        command.args(env::args_os().skip(1)).arg(SUPERVISED_ARG).stderr(Stdio::piped());
        let mut child = command.spawn().ok()?;

        let tail = Arc::new(Mutex::new(VecDeque::new()));
        let (done_sender, done_receiver) = mpsc::channel();
        if let Some(stderr) = child.stderr.take() {
            let tail = Arc::clone(&tail);
            thread::spawn(move || {
                forward_stderr(stderr, &tail);
                let _ = done_sender.send(());
            });
        }

        let status: ExitStatus;
        if let Ok(exit_status) = child.wait() {
            status = exit_status;
        } else {
            return Some(1);
        }

        if status.code() == Some(RESTART_EXIT_CODE) {
            continue;
        }

        if is_crash(status) {
            // Webview processes inherit stderr and may outlive the app, so EOF may never come.
            let _ = done_receiver.recv_timeout(STDERR_DRAIN_TIMEOUT);

            let guard = tail.lock().expect("Supervisor stderr tail lock poisoned");
            let lines: String = guard.iter().map(String::as_str).collect();
            let mut body = format!("{}\n\n--- stderr ---\n{}", status, lines);
            if let Some(app_log) = read_app_log_tail(TAIL_LINES) {
                body.push_str(&format!("\n--- app log ---\n{}", app_log));
            }

            if let Err(err) = write_report("crash", &body) {
                let _ = writeln!(io::stderr(), "Failed to write crash log: {:#?}", err);
            }
        }

        return Some(status.code().unwrap_or(1));
    }
}
