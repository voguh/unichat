/*!******************************************************************************
 * Copyright (c) 2024-2027 Voguh
 *
 * This program and the accompanying materials are made
 * available under the terms of the Eclipse Public License 2.0
 * which is available at https://www.eclipse.org/legal/epl-2.0/
 *
 * SPDX-License-Identifier: EPL-2.0
 ******************************************************************************/

use if_addrs::IfAddr;
use if_addrs::get_if_addrs;
use tauri::AppHandle;
use tauri::Runtime;

use crate::THIRD_PARTY_LICENSES;
use crate::api;
use crate::api::UniChatReleaseInfo;
use crate::crash;
use crate::events;
use crate::events::UniChatClearEventPayload;
use crate::events::UniChatEvent;
use crate::utils::get_current_timestamp;
use crate::utils::userstore::flush_userstore;

pub mod addon;
pub mod currency;
pub mod emulator;
pub mod gallery;
pub mod plugins;
pub mod scrapers;
pub mod store;
pub mod tour;
pub mod userstore;
pub mod widgets;

/* ========================================================================== */

#[tauri::command]
pub async fn dispatch_clear_chat<R: Runtime>(_app: AppHandle<R>) -> Result<(), String> {
    let timestamp_usec = get_current_timestamp();

    #[rustfmt::skip]
    let event = UniChatEvent::Clear(UniChatClearEventPayload {
        platform: None,

        timestamp: timestamp_usec
    });

    events::emit(event);

    return Ok(());
}

/* ========================================================================== */

#[tauri::command]
pub async fn get_releases<R: Runtime>(_app: AppHandle<R>) -> Result<UniChatReleaseInfo, String> {
    return api::get_release_info().map_err(|e| format!("Failed to get releases: {:#?}", e));
}

/* ========================================================================== */

fn is_virtual_interface(name: &str) -> bool {
    let name = name.to_lowercase();

    let blocked = [
        "docker",
        "br-",
        "veth",
        "virbr",
        "tun",
        "tap",
        "wg",
        "lxc",
        "vethernet",
        "hyper-v",
        "wsl",
        "dockernat",
        "virtualbox",
        "vmware"
    ];

    return blocked.iter().any(|b| name.contains(b));
}

#[tauri::command]
pub async fn get_system_hosts<R: Runtime>(_app: AppHandle<R>) -> Result<Vec<String>, String> {
    let ifaces = get_if_addrs().map_err(|e| format!("An error occurred on get network interfaces: {:#?}", e))?;

    let mut lan_ips: Vec<String> = Vec::new();
    for iface in ifaces {
        if iface.is_loopback() || is_virtual_interface(&iface.name) {
            continue;
        }

        if let IfAddr::V4(v4) = iface.addr {
            let ip = v4.ip;
            if ip.is_private() && !ip.is_loopback() && !ip.is_link_local() {
                lan_ips.push(ip.to_string());
            }
        } else if let IfAddr::V6(v6) = iface.addr {
            let ip = v6.ip;
            if ip.is_unique_local() {
                lan_ips.push(ip.to_string());
            }
        }
    }

    return Ok(lan_ips);
}

/* ========================================================================== */

#[tauri::command]
pub async fn get_third_party_licenses<R: Runtime>(_app: AppHandle<R>) -> Result<Vec<serde_json::Value>, String> {
    return serde_json::from_str(THIRD_PARTY_LICENSES).map_err(|e| format!("Invalid third party licenses: {:#?}", e));
}

/* ========================================================================== */

#[tauri::command]
pub async fn restart_app<R: Runtime>(app: AppHandle<R>) -> Result<(), String> {
    flush_userstore().map_err(|e| format!("Failed to flush userstore to disk: {:#?}", e))?;
    // Tauri's restart keeps the arguments, so the new process would think it is supervised.
    if crash::is_supervised() {
        app.exit(crash::RESTART_EXIT_CODE);
    } else {
        app.request_restart();
    }

    return Ok(());
}
