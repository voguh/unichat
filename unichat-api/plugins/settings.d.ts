/*!******************************************************************************
 * Copyright (c) 2026 Voguh
 *
 * This program and the accompanying materials are made
 * available under the terms of the Eclipse Public License 2.0
 * which is available at https://www.eclipse.org/legal/epl-2.0/
 *
 * SPDX-License-Identifier: EPL-2.0
 ******************************************************************************/

/// <reference types="jquery" />
declare global {
    interface UniChatAPI {
        getUserStoreItem(key: string): Promise<string | null>;
        setUserStoreItem(key: string, value: string | null): Promise<void>;
    }

    var UniChatAPI: UniChatAPI;
}

export {};
