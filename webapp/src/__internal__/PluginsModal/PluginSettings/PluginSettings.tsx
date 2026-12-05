/*!******************************************************************************
 * Copyright (c) 2026 Voguh
 *
 * This program and the accompanying materials are made
 * available under the terms of the Eclipse Public License 2.0
 * which is available at https://www.eclipse.org/legal/epl-2.0/
 *
 * SPDX-License-Identifier: EPL-2.0
 ******************************************************************************/

import type * as PReact from "preact";
import { useEffect, useRef } from "preact/hooks";

import { convertFileSrc } from "@tauri-apps/api/core";

import { userStoreService } from "unichat/services/userStoreService";

import styles from "./styles.module.css";

/* ========================================================================== */

const JSONRPC_METHOD_NOT_FOUND = -32601;
const JSONRPC_INTERNAL_ERROR = -32603;

enum PluginSettingsMethod {
    USERSTORE_GET = "userstore:get",
    USERSTORE_SET = "userstore:set"
}

interface PluginSettingsRequest {
    jsonrpc: "2.0";
    id: string;
    method: PluginSettingsMethod;
    params: unknown[];
}

interface PluginSettingsResponse {
    jsonrpc: "2.0";
    id: string;
    result?: unknown;
    error?: { code: number; message: string };
}

/* ========================================================================== */

interface Props {
    pluginId: string;
}

export function PluginSettings({ pluginId }: Props): PReact.ComponentChildren {
    const iframeRef = useRef<HTMLIFrameElement>(null);

    useEffect(() => {
        async function handleMessage(event: MessageEvent<PluginSettingsRequest>): Promise<void> {
            if (event.source !== (iframeRef.current as HTMLIFrameElement).contentWindow) {
                return;
            }

            const { id, method, params } = event.data;
            const target = event.source as Window;

            try {
                let result: unknown = null;
                if (method === PluginSettingsMethod.USERSTORE_GET) {
                    result = await userStoreService.getItem(`${pluginId}:${params[0]}`);
                } else if (method === PluginSettingsMethod.USERSTORE_SET) {
                    await userStoreService.setItem(`${pluginId}:${params[0]}`, params[1]);
                } else {
                    const error = { code: JSONRPC_METHOD_NOT_FOUND, message: "Method not found" };
                    const response: PluginSettingsResponse = { jsonrpc: "2.0", id, error };
                    target.postMessage(response, "*");
                    return;
                }

                const response: PluginSettingsResponse = { jsonrpc: "2.0", id, result };
                target.postMessage(response, "*");
            } catch (error) {
                const message = (error as Error).message;
                const response: PluginSettingsResponse = {
                    jsonrpc: "2.0",
                    id,
                    error: { code: JSONRPC_INTERNAL_ERROR, message }
                };
                target.postMessage(response, "*");
            }
        }

        window.addEventListener("message", handleMessage);

        return () => window.removeEventListener("message", handleMessage);
    }, [pluginId]);

    return (
        <iframe
            ref={iframeRef}
            className={styles.root}
            src={`${convertFileSrc(pluginId, "unichat-plugin")}/`}
            sandbox="allow-scripts"
            title="Plugin Settings"
        />
    );
}
