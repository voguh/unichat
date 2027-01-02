const searchQuery = new URLSearchParams(window.location.search);
const IS_IN_OBS_DOCK = searchQuery.get("obs_dock") === "true";
const MAXIMUM_MESSAGES = parseInt(searchQuery.get("max_messages") ?? "50", 10);

/* <<==== FIELDS TO JS VARIABLES ====>> */
const SHOW_PLATFORM_BADGE = "{{platformBadge}}" === "true";
const EXIT_DELAY = parseInt("{{exitDelay}}", 10);
const DONATE_TEMPLATE_MESSAGE = "{{donateTemplateMessage}}";
const SPONSOR_TEMPLATE_MESSAGE = "{{sponsorTemplateMessage}}";
const SPONSOR_GIFT_TEMPLATE_MESSAGE = "{{sponsorGiftTemplateMessage}}";
const RAID_TEMPLATE_MESSAGE = "{{raidTemplateMessage}}";
const RAID_VIEWERS_DEFAULT_TEXT = "{{raidViewersDefaultText}}";
const REDEMPTION_TEMPLATE_MESSAGE = "{{redemptionTemplateMessage}}";
const CHEER_TEMPLATE_MESSAGE = "{{cheerTemplateMessage}}";
/* <<== END FIELDS TO JS VARIABLES ==>> */

const MAIN_CONTAINER = document.querySelector("#main-container");
const MESSAGE_TEMPLATE = document.querySelector("#chatlist_item").innerHTML;
const DONATE_TEMPLATE = document.querySelector("#donate_item").innerHTML;
const SPONSOR_TEMPLATE = document.querySelector("#sponsor_item").innerHTML;
const SPONSOR_GIFT_TEMPLATE = document.querySelector("#sponsor-gift_item").innerHTML;
const RAID_TEMPLATE = document.querySelector("#raid_item").innerHTML;
const REDEMPTION_TEMPLATE = document.querySelector("#redemption_item").innerHTML;
const CHEER_TEMPLATE = document.querySelector("#cheer_item").innerHTML;

function escapeText(text) {
    return String(text ?? "")
        .replace(/&/g, '&amp;')
        .replace(/\</g, '&lt;')
        .replace(/\>/g, '&gt;')
        .replace(/"/g, '&quot;')
        .replace(/'/g, '&#39;')
        .replace(/\{/g, '&#123;')
        .replace(/\}/g, '&#125;');
}

function buildBadges(badges) {
    let badgeJoin = ''

    for (const badge of badges) {
        badgeJoin+=`<img src="${badge.url}" class="badge" />`
    }

    return badgeJoin;
}

function buildMessage(message, emotes) {
    if (message == null || typeof message !== "string" || message.trim().length === 0) {
        return "";
    }

    if (!emotes || !Array.isArray(emotes) || emotes.length === 0) {
        return escapeText(message);
    }

    const emotesMap = new Map(emotes.map(emote => [emote.code, emote.url]));
    const processedWords = message.split(' ').map(word => {
        const emoteUrl = emotesMap.get(word);
        return emoteUrl ? `<img src="${emoteUrl}" />` : escapeText(word);
    });

    return processedWords.join(' ');
}

function parseTierName(platform, tier) {
    if (tier == null) {
        return "";
    }

    if (platform === "twitch" && tier.toLowerCase() !== "prime") {
        return parseInt(tier, 10) / 1000
    }

    return tier;
}

function enrichMessage(text, data) {
    let enrichedText = text;

    for (const [rawKey, value] of Object.entries(data)) {
        const key = `{${rawKey}}`;
        const snakeKey = key.replace(/([A-Z])/g, "_$1").toLowerCase();

        if (rawKey === "tier") {
            const tierName = parseTierName(data.platform, value);
            enrichedText = enrichedText.replaceAll(key, () => tierName);
            enrichedText = enrichedText.replaceAll(snakeKey, () => tierName);
        } else if (rawKey === "platform") {
            enrichedText = enrichedText.replaceAll(key, () => value);
            enrichedText = enrichedText.replaceAll(snakeKey, () => value);
        } else if (rawKey === "viewerCount") {
            const viewerCount = value > 1 ? value : RAID_VIEWERS_DEFAULT_TEXT;
            enrichedText = enrichedText.replaceAll(key, () => viewerCount);
            enrichedText = enrichedText.replaceAll(snakeKey, () => viewerCount);
        } else if (rawKey === "messageText") {
            enrichedText = enrichedText.replaceAll(key, () => buildMessage(value, data.emotes));
            enrichedText = enrichedText.replaceAll(snakeKey, () => buildMessage(value, data.emotes));
        } else if (rawKey === "authorBadges") {
            enrichedText = enrichedText.replaceAll(key, () => buildBadges(value));
            enrichedText = enrichedText.replaceAll(snakeKey, () => buildBadges(value));
        } else {
            const safeValue = escapeText(value);
            enrichedText = enrichedText.replaceAll(key, () => safeValue);
            enrichedText = enrichedText.replaceAll(snakeKey, () => safeValue);
        }
    }

    return enrichedText;
}

function removeChildren() {
    if(MAIN_CONTAINER.children.length > MAXIMUM_MESSAGES) {
        MAIN_CONTAINER.firstChild.remove();
        requestAnimationFrame(removeChildren);
    }
}

// Dispatch every time when websocket is connected (or reconnected)
window.addEventListener("unichat:connected", function () {
    // This listener doesn't receive any data, actually it just notifies
    // that connection is established or re-established.

    if (EXIT_DELAY > 0 && !MAIN_CONTAINER.classList.contains("with-exit-animation")) {
        MAIN_CONTAINER.classList.add("with-exit-animation");
    }

    if (IS_IN_OBS_DOCK) {
        MAIN_CONTAINER.classList.add("obs-dock");
    }
});

window.addEventListener("unichat:event", function ({ detail: event }) {
    const isAtBottom = MAIN_CONTAINER.scrollHeight - MAIN_CONTAINER.scrollTop <= MAIN_CONTAINER.clientHeight + 20;

    if (SHOW_PLATFORM_BADGE && event != null && event.data != null && Array.isArray(event.data.authorBadges)) {
        let imgUrl;
        if (event.data.platform === "youtube") {
            imgUrl = `${window.location.pathname}/assets/platform_badge_youtube.png`;
        } else if (event.data.platform === "twitch") {
            imgUrl = `${window.location.pathname}/assets/platform_badge_twitch.png`;
        }

        if (imgUrl != null) {
            event.data.authorBadges.unshift({ code: "platform", url: imgUrl })
        }
    }

    if (event.type === 'unichat:remove_message') {
        /** @type {import("../unichat").UniChatEventRemoveMessage['data']} */
        const data = event.data;
        MAIN_CONTAINER.querySelector(`div[data-id="${data.messageId}"]`)?.remove();
    } else if (event.type === 'unichat:remove_author') {
        /** @type {import("../unichat").UniChatEventRemoveAuthor['data']} */
        const data = event.data;
        const messages = MAIN_CONTAINER.querySelectorAll(`div[data-from="${data.authorId}"]`);
        for (const message of (messages ?? [])) {
            message.remove();
        }
    } else if (event.type === 'unichat:clear') {
        MAIN_CONTAINER.innerHTML = '';
    } else {
        let htmlTemplate;

        if (event.type === "unichat:message") {
            /** @type {import("../unichat").UniChatEventMessage['data']} */
            const data = event.data;

            htmlTemplate = enrichMessage(MESSAGE_TEMPLATE, data);
            htmlTemplate = htmlTemplate.replace("{twitch_gif}", () => data.flags["unichat:twitch_gif"] ?? "false");
        } else if (event.type === "unichat:donate") {
            /** @type {import("../unichat").UniChatEventDonate['data']} */
            const data = event.data;

            htmlTemplate = enrichMessage(DONATE_TEMPLATE, data);
            htmlTemplate = htmlTemplate.replace("{donate_meta}", () => enrichMessage(DONATE_TEMPLATE_MESSAGE, data));
        } else if (event.type === "unichat:sponsor") {
            /** @type {import("../unichat").UniChatEventSponsor['data']} */
            const data = event.data;

            htmlTemplate = enrichMessage(SPONSOR_TEMPLATE, data);
            htmlTemplate = htmlTemplate.replace("{sponsor_meta}", () => enrichMessage(SPONSOR_TEMPLATE_MESSAGE, data));
        } else if (event.type === "unichat:sponsor_gift") {
            /** @type {import("../unichat").UniChatEventSponsorGift['data']} */
            const data = event.data;

            htmlTemplate = enrichMessage(SPONSOR_GIFT_TEMPLATE, data);
            htmlTemplate = htmlTemplate.replace("{sponsor_gift_meta}", () => enrichMessage(SPONSOR_GIFT_TEMPLATE_MESSAGE, data));
        } else if (event.type === "unichat:raid") {
            /** @type {import("../unichat").UniChatEventRaid['data']} */
            const data = event.data;

            htmlTemplate = enrichMessage(RAID_TEMPLATE, data);
            htmlTemplate = htmlTemplate.replace("{raid_meta}", () => enrichMessage(RAID_TEMPLATE_MESSAGE, data));
        } else if (event.type === "unichat:redemption") {
            /** @type {import("../unichat").UniChatEventRedemption['data']} */
            const data = event.data;

            htmlTemplate = enrichMessage(REDEMPTION_TEMPLATE, data);
            htmlTemplate = htmlTemplate.replace("{redemption_meta}", () => enrichMessage(REDEMPTION_TEMPLATE_MESSAGE, data));
        } else if (event.type === "unichat:cheer") {
            /** @type {import("../unichat").UniChatEventCheer['data']} */
            const data = event.data;

            htmlTemplate = enrichMessage(CHEER_TEMPLATE, data);
            htmlTemplate = htmlTemplate.replace("{cheer_meta}", () => enrichMessage(CHEER_TEMPLATE_MESSAGE, data));
        }

        if (htmlTemplate != null && MAIN_CONTAINER.querySelector(`div[data-id="${event.data.messageId}"]`) == null) {
            $(MAIN_CONTAINER).append(htmlTemplate);
        }
    }

    if(isAtBottom) {
        MAIN_CONTAINER.scrollTop = MAIN_CONTAINER.scrollHeight;
    }

    requestAnimationFrame(removeChildren);
});
