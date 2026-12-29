/*!******************************************************************************
 * Copyright (c) 2025-2026 Voguh
 *
 * This program and the accompanying materials are made
 * available under the terms of the Eclipse Public License 2.0
 * which is available at https://www.eclipse.org/legal/epl-2.0/
 *
 * SPDX-License-Identifier: EPL-2.0
 ******************************************************************************/

use std::sync::LazyLock;

use regex::Regex;

use crate::currency;
use crate::events::UniChatDonateEventPayload;
use crate::events::UniChatEvent;
use crate::events::UniChatMessageEventPayload;
use crate::utils::normalize_value;
use crate::utils::random_color_by_seed;

/* ========================================================================== */

pub const LIVEPIX_USER_ID: &str = "724505426";

static DONATE_MESSAGE: LazyLock<Regex> = LazyLock::new(|| {
    return Regex::new(r"^(.+?) mandou R\$\s?([\d.,]+)(?: e disse: (.*))?$")
        .expect("LivePix::DONATE_MESSAGE regex is invalid");
});

/* ========================================================================== */

pub fn parse(payload: UniChatMessageEventPayload) -> UniChatEvent {
    if let Some(captures) = DONATE_MESSAGE.captures(&payload.message_text) {
        if let Ok(amount) = normalize_value(&captures[2]) {
            let donor_name = String::from(&captures[1]);
            let message_text = captures.get(3).map(|m| String::from(m.as_str()));
            let (value, currency, original_value, original_currency) = currency::apply(amount, "R$");

            return UniChatEvent::Donate(UniChatDonateEventPayload {
                channel_id: payload.channel_id,
                channel_name: payload.channel_name,

                platform: payload.platform,
                flags: payload.flags,

                author_id: payload.author_id,
                author_username: payload.author_username,
                author_display_color: random_color_by_seed(&donor_name),
                author_display_name: donor_name,
                author_profile_picture_url: payload.author_profile_picture_url,
                author_badges: Vec::new(),
                author_type: payload.author_type,

                value: value,
                currency: currency,

                original_value: original_value,
                original_currency: original_currency,

                message_id: payload.message_id,
                message_text: message_text,
                emotes: payload.emotes,

                timestamp: payload.timestamp
            });
        }
    }

    return UniChatEvent::Message(payload);
}
