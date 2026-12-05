/*!******************************************************************************
 * Copyright (c) 2026 Voguh
 *
 * This program and the accompanying materials are made
 * available under the terms of the Eclipse Public License 2.0
 * which is available at https://www.eclipse.org/legal/epl-2.0/
 *
 * SPDX-License-Identifier: EPL-2.0
 ******************************************************************************/

use std::fs;

use percent_encoding::percent_decode_str;
use tauri::UriSchemeContext;
use tauri::Wry;
use tauri::http::Request;
use tauri::http::Response;
use tauri::http::StatusCode;
use tauri::http::header;

use crate::plugins::PluginMetadata;
use crate::plugins::get_plugins;
use crate::utils::safe_guard_path;

/* ========================================================================== */

pub const SETTINGS_PROTOCOL: &str = "unichat-plugin";

static SETTINGS_TEMPLATE: &str = include_str!("./static/settings.html.template");

/* ========================================================================== */

fn respond(status: StatusCode, content_type: &str, body: Vec<u8>) -> Response<Vec<u8>> {
    return Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(body)
        .expect("Failed to build HTTP response");
}

fn respond_error(status: StatusCode, message: String) -> Response<Vec<u8>> {
    return respond(status, "text/plain; charset=utf-8", message.into_bytes());
}

fn serve_settings_html(plugin: &PluginMetadata) -> Response<Vec<u8>> {
    match fs::read_to_string(plugin.get_settings_html_path()) {
        Ok(html) => {
            let content = SETTINGS_TEMPLATE.replace("{{PLUGIN_SETTINGS_HTML}}", &html);
            return respond(StatusCode::OK, "text/html; charset=utf-8", content.into_bytes());
        }
        Err(err) => {
            log::error!(target: &plugin.id, "Failed to read settings html: {:#?}", err);
            return respond_error(StatusCode::NOT_FOUND, format!("Plugin '{}' has no settings", plugin.id));
        }
    }
}

fn serve_settings_file(plugin: &PluginMetadata, file_path: &str) -> Response<Vec<u8>> {
    let path;
    match safe_guard_path(&plugin.get_settings_path(), file_path) {
        Ok(value) => path = value,
        Err(err) => {
            log::warn!(target: &plugin.id, "Rejected settings file request: {:#?}", err);
            return respond_error(StatusCode::BAD_REQUEST, format!("Invalid path '{}'", file_path));
        }
    }

    match fs::read(&path) {
        Ok(bytes) => {
            let content_type = mime_guess::from_path(&path).first_or_octet_stream().to_string();
            return respond(StatusCode::OK, &content_type, bytes);
        }
        Err(_) => {
            return respond_error(StatusCode::NOT_FOUND, format!("File '{}' not found", file_path));
        }
    }
}

/* ========================================================================== */

pub fn handle_settings_protocol(_ctx: UriSchemeContext<'_, Wry>, request: Request<Vec<u8>>) -> Response<Vec<u8>> {
    let raw_path = request.uri().path().trim_start_matches('/');
    let path;
    match percent_decode_str(raw_path).decode_utf8() {
        Ok(value) => path = value,
        Err(_) => {
            return respond_error(StatusCode::BAD_REQUEST, format!("Invalid path '{}'", raw_path));
        }
    }

    let (plugin_id, file_path) = path.split_once('/').unwrap_or((&path, ""));

    let plugins = get_plugins();
    if let Some(plugin) = plugins.iter().find(|p| p.id == plugin_id) {
        if file_path.is_empty() {
            return serve_settings_html(plugin);
        }

        return serve_settings_file(plugin, file_path);
    }

    return respond_error(StatusCode::NOT_FOUND, format!("Plugin '{}' not found", plugin_id));
}
