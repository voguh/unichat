/*!******************************************************************************
 * Copyright (c) 2025-2026 Voguh
 *
 * This program and the accompanying materials are made
 * available under the terms of the Eclipse Public License 2.0
 * which is available at https://www.eclipse.org/legal/epl-2.0/
 *
 * SPDX-License-Identifier: EPL-2.0
 ******************************************************************************/

use anyhow::Error;

use crate::events::UniChatEvent;
use crate::twitch::irc::IRCMessage;
use crate::twitch::mapper::get_tag;

mod cheer;
mod livepix;
mod message;

/* ========================================================================== */

pub fn parse(channel: String, text: String, message: &IRCMessage) -> Result<Option<UniChatEvent>, Error> {
    let tags = &message.tags;

    let is_local = get_tag(tags, "source-room-id").is_none_or(|source| get_tag(tags, "room-id") == Some(source));
    if is_local && tags.contains_key("bits") {
        return cheer::parse(channel, text, message, tags);
    }

    return message::parse(channel, text, message, tags, is_local);
}
