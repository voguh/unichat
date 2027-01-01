/*!******************************************************************************
 * Copyright (c) 2027 Voguh
 *
 * This program and the accompanying materials are made
 * available under the terms of the Eclipse Public License 2.0
 * which is available at https://www.eclipse.org/legal/epl-2.0/
 *
 * SPDX-License-Identifier: EPL-2.0
 ******************************************************************************/

use std::env;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use anyhow::Error;
use anyhow::anyhow;

use crate::UNICHAT_IDENTIFIER;
use crate::UNICHAT_NAME;
use crate::UNICHAT_VERSION;
use crate::utils::get_current_timestamp;

/* ========================================================================== */

const MAX_REPORTS: usize = 10;

// Mirrors Tauri's `app_log_dir()`, which needs an `AppHandle` that may not exist yet.
fn resolve_log_dir() -> Option<PathBuf> {
    let log_dir: PathBuf;
    if cfg!(target_os = "macos") {
        let home_dir = dirs::home_dir()?;
        log_dir = home_dir.join("Library/Logs").join(UNICHAT_IDENTIFIER);
    } else {
        let data_dir = dirs::data_local_dir()?;
        log_dir = data_dir.join(UNICHAT_IDENTIFIER).join("logs");
    }

    return Some(log_dir);
}

pub fn read_app_log_tail(max_lines: usize) -> Option<String> {
    let log_file = resolve_log_dir()?.join(format!("{}.log", UNICHAT_NAME));
    let content = fs::read(log_file).ok()?;
    let content = String::from_utf8_lossy(&content);
    let lines: Vec<&str> = content.lines().collect();

    return Some(lines[lines.len().saturating_sub(max_lines)..].join("\n"));
}

// Best effort: the report is already on disk, so failures here are ignored.
fn prune(dir: &Path) {
    let mut reports = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let file_name = entry.file_name();
            let name = file_name.to_string_lossy();
            let is_report = name.starts_with("panic-") || name.starts_with("crash-");
            if is_report && name.ends_with(".log") {
                if let Ok(modified) = entry.metadata().and_then(|m| m.modified()) {
                    reports.push((modified, entry.path()));
                }
            }
        }
    }

    reports.sort_by(|a, b| b.cmp(a));
    for (_, path) in reports.into_iter().skip(MAX_REPORTS) {
        let _ = fs::remove_file(path);
    }
}

pub fn write_report(kind: &str, body: &str) -> Result<(), Error> {
    let log_dir = resolve_log_dir().ok_or_else(|| anyhow!("Failed to resolve crashes directory"))?;
    let dir = log_dir.join("crashes");
    fs::create_dir_all(&dir)?;

    let file_name = format!("{}-{}.log", kind, get_current_timestamp());
    let header = format!("UniChat v{}\n{} {}", *UNICHAT_VERSION, env::consts::OS, env::consts::ARCH);
    let report = format!("{}\n\n{}\n", header, body);

    // Panics in the same millisecond share the file name, so append instead of truncating.
    let mut file = OpenOptions::new().create(true).append(true).open(dir.join(file_name))?;
    file.write_all(report.as_bytes())?;
    prune(&dir);

    return Ok(());
}
