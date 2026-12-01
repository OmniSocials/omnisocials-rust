use serde_json::Value;

use crate::client::{encode_path_segment, Client};
use crate::error::Error;
use crate::types::{
    AutomationResultsParams, CreateAutomationParams, ListAutomationEventsParams,
    ListAutomationsParams, UpdateAutomationParams,
};

/// `client.automations()`: comment-to-DM automations. An automation answers
/// a keyword in an Instagram comment (or a DM, or a story reply) with a DM,
/// once per person, with an optional public reply under the comment. With
/// `platform` `"facebook"` it runs on a Facebook Page instead, and the DM
/// lands in Messenger (a Page has no story replies). With `platform` `"x"`
/// it answers a keyword in a DM to the X account (`dm` kind only, no post,
/// no public reply) while X DMs are on for the workspace; every X answer
/// ends with "Reply STOP to stop automatic messages." and a person who
/// replies STOP gets no automatic DM again. Meta rules, the same on
/// Instagram and Facebook: one private reply per comment, within 7 days.
/// OmniSocials caps sends at 700 DMs an hour per account on Instagram and
/// Facebook, and at 15 per 15 minutes and 450 a day on X; an answer over a
/// cap waits in a queue (`queued`) for up to about a day on Instagram and
/// Facebook (an hour on X). The scopes are
/// opt-in on the API key: `automations:read` for `list`, `get`,
/// `list_events`, `results` and `event_story`, `automations:write` for `create`, `update` and `delete`
/// (and for [`crate::CreatePostParams::comment_dm_automation`]).
#[derive(Debug, Clone, Copy)]
pub struct Automations<'a> {
    pub(crate) client: &'a Client,
}

impl Automations<'_> {
    /// `GET /automations` - list the workspace's comment-to-DM automations,
    /// optionally by `status` (`"active"`, `"paused"`, `"completed"`), by
    /// `platform` (`"instagram"`, `"facebook"`, `"x"`) or by the OmniSocials
    /// `post_id` they are bound to. Requires the `automations:read` scope
    /// (opt-in on the API key).
    pub async fn list(&self, params: ListAutomationsParams) -> Result<Value, Error> {
        let mut query = Vec::new();
        if let Some(status) = params.status {
            query.push(("status", status));
        }
        if let Some(platform) = params.platform {
            query.push(("platform", platform));
        }
        if let Some(post_id) = params.post_id {
            query.push(("post_id", post_id));
        }
        self.client.get("/automations", query).await
    }

    /// `GET /automations/:id` - fetch a single automation. Requires the
    /// `automations:read` scope (opt-in on the API key).
    pub async fn get(&self, id: &str) -> Result<Value, Error> {
        self.client
            .get(&format!("/automations/{}", encode_path_segment(id)), Vec::new())
            .await
    }

    /// `POST /automations` - create a comment-to-DM automation. `platform`
    /// `"facebook"` runs it on a Facebook Page (the DM lands in Messenger);
    /// `"x"` answers DMs to the X account (`trigger.kinds` `["dm"]`, no post;
    /// an active one needs X DMs on, else `409 x_dms_off`, while `status`
    /// `"paused"` always saves). Bind it to one post with `post_id` (an OmniSocials post that goes to
    /// the channel, scheduled or live; one automation per post and
    /// platform), `instagram_media_id` (an Instagram post published outside
    /// OmniSocials) or `facebook_post_id` (a Page post published outside
    /// OmniSocials; implies `"facebook"`), at most one; a `trigger` with
    /// `"scope": "next_post"` or `"any"` needs none. `actions` is required
    /// (`dm.text`, max 1000 characters). `actions.follow_gate` (Follow
    /// first, Instagram only) sends the link only to people who follow the
    /// account; a person who has not followed yet is an event with outcome
    /// `"waiting"` (see [`CreateAutomationParams::actions`]).
    /// `actions.follow_up` (Instagram and Facebook) sends one more DM
    /// `delay_hours` (1 to 23, default 23) after the answer; on an Instagram
    /// comment with Follow first off the first DM becomes a tap step and the
    /// event is `"waiting"` until the tap. `actions.dm.button` (Instagram
    /// and Facebook; `url` an `https://` address of up to 900 characters)
    /// puts a link button under the DM; with a button the DM
    /// text holds 640 characters, and taps are counted through a short link
    /// on OmniSocials that forwards to the address (see
    /// [`CreateAutomationParams::actions`]). Requires the
    /// `automations:write` scope (opt-in on the API key). Errors:
    /// `400 validation_error`, `400 follow_gate_instagram_only`,
    /// `400 follow_up_not_supported` (a follow-up switched on on X),
    /// `400 dm_button_not_supported` (a DM button on X: X has no buttons in
    /// DMs, put the link in the DM text),
    /// `400 post_not_instagram`, `400 post_not_facebook`,
    /// `400 post_required`, `404 post_not_found`,
    /// `404 instagram_media_not_found`, `404 facebook_post_not_found`,
    /// `409 instagram_not_connected`, `409 instagram_needs_reauth`,
    /// `409 facebook_not_connected`, `409 facebook_needs_reauth`,
    /// `409 x_not_connected`, `409 x_dms_off`, `409 automation_exists` (the
    /// error body also carries `automation_id`).
    pub async fn create(&self, params: CreateAutomationParams) -> Result<Value, Error> {
        self.client.post_json("/automations", &params).await
    }

    /// `PATCH /automations/:id` - partial update. Each section (`trigger`,
    /// `actions`, `limits`) is merged into the stored one; keys you omit
    /// keep their value: new `trigger.keywords` keep the kinds, the scope
    /// and the match; a new `actions.dm.text` keeps the public reply;
    /// `limits.stop_at` keeps `max_sends`. `public_reply.enabled: false` or
    /// `variations: []` turns the public reply off; `follow_gate.enabled:
    /// false` turns Follow first off and keeps its texts, new texts keep the
    /// switch, and `"follow_gate": null` turns it off; `follow_up` merges
    /// the same way (`tap` key by key, `"button": null` removes the button,
    /// `null`, `false` or `{"enabled": false}` turns it off and keeps the
    /// texts); `"dm": {"button": null}` removes the link button under the
    /// DM, a new one replaces it and leaving it out keeps it;
    /// `limits.max_sends: null` removes that limit. `status: "paused"` pauses and `"active"`
    /// resumes; another `post_id` / `instagram_media_id` /
    /// `facebook_post_id` moves the automation to that post. The platform
    /// cannot change (`400 platform_immutable`). `status: "active"` on an X
    /// automation needs X DMs on for the workspace (`409 x_dms_off`). A
    /// `completed` automation starts again when its limits or trigger
    /// change. Requires the
    /// `automations:write` scope. `400 no_fields` when the body is empty;
    /// `400 follow_up_not_supported` for a follow-up switched on on an X
    /// automation; `400 dm_button_not_supported` for a DM button on an X
    /// automation.
    pub async fn update(&self, id: &str, params: UpdateAutomationParams) -> Result<Value, Error> {
        self.client
            .patch_json(&format!("/automations/{}", encode_path_segment(id)), &params)
            .await
    }

    /// `DELETE /automations/:id` - delete an automation. Resolves to
    /// [`Value::Null`] (204). Requires the `automations:write` scope.
    pub async fn delete(&self, id: &str) -> Result<Value, Error> {
        self.client
            .delete(&format!("/automations/{}", encode_path_segment(id)))
            .await
    }

    /// `GET /automations/:id/events` - the automation's activity: one event
    /// per person it answered, skipped or failed on. Filter by `outcome`
    /// (`"sent"`, `"skipped"`, `"failed"`, `"pending"`, `"queued"`,
    /// `"opted_out"`, `"waiting"`: Follow first or the tap step of a
    /// follow-up; `"not_sent"`: `skipped` and `failed` together, the people
    /// who got no DM) and by `filter` (`"clicked"`: people who tapped the DM's
    /// link button; `"answered"`: people who wrote back within 7 days of the
    /// answer); `limit` is 1 to 100 (default 25), `offset` skips. Requires
    /// the `automations:read` scope.
    ///
    /// The response is not the plain list envelope: `{"data": [...],
    /// "counts": {"sent": 12, "skipped": 3}, "pagination": {...}}`, where
    /// `counts` is the number of events per outcome (an outcome with no
    /// events is left out), plus `clicked` and `answered` (counted over all
    /// events of the automation; they overlap the outcome counts, so do not
    /// add them up). Each event carries `kind` (`comment`, `dm`,
    /// `story_reply`), `outcome`, `reason` / `reason_label` (X adds the skip
    /// reasons `dms_closed`, `no_credits`, `opted_out` and
    /// `automation_off`; Follow first adds `already_waiting`;
    /// `plan_inactive` = the organisation had no active plan or trial, so
    /// nothing was sent), `person`
    /// (`id`, `username`; on Facebook the person's name, since Facebook has
    /// no @handle), `trigger_id`, `trigger_text`, `message` (the DM
    /// sent), `public_reply`, `platform_message_id`, `follow_gate` (Follow
    /// first: `state` `"waiting"` or `"done"`, `asked_at`, `taps`,
    /// `followed`, `checked`, `after_ask`, `mode`; else null; `mode` is
    /// `"follow"`, or `"tap"` for the tap step of a follow-up, which checks
    /// no follow: `checked` stays false and `followed` is null after the
    /// tap), `follow_up` (the follow-up of this answer: `state`
    /// `"scheduled"`, `"sending"`, `"sent"`, `"skipped"` or `"failed"`,
    /// `due_at`, `sent_at`, `reason`, `reason_label`,
    /// `platform_message_id`; else null. `reason` only on `skipped` and
    /// `failed`: `automation_off`, `follow_up_off`, `plan_inactive`,
    /// `opted_out`, `team_answered`, `window_closed` (the person's last tap
    /// or message is older than 24 hours minus 15 minutes) or
    /// `cannot_message` for a skip, the platform's error text or
    /// `interrupted` (a send that died midway, never sent again) for a
    /// failure; `reason_label` = the skip in plain words, or the error
    /// text; `clicked_at` = the first tap on the follow-up's link button),
    /// `linked` (the answer carried a link button that counts taps),
    /// `clicked_at` (the first tap on the DM's link button, or null),
    /// `replied_at` (when the person wrote back within 7 days of the
    /// answer, the first time only, or null), `match` (`{"keyword", "word"}`
    /// when the comment or message matched a keyword in another form, such
    /// as "LINKS" for "link", else null; `word` is null on a `dm` or
    /// `story_reply` event without the `inbox:read` scope), `created_at`
    /// and `sent_at`.
    pub async fn list_events(
        &self,
        id: &str,
        params: ListAutomationEventsParams,
    ) -> Result<Value, Error> {
        let mut query = Vec::new();
        if let Some(outcome) = params.outcome {
            query.push(("outcome", outcome));
        }
        if let Some(filter) = params.filter {
            query.push(("filter", filter));
        }
        if let Some(limit) = params.limit {
            query.push(("limit", limit.to_string()));
        }
        if let Some(offset) = params.offset {
            query.push(("offset", offset.to_string()));
        }
        self.client
            .get(&format!("/automations/{}/events", encode_path_segment(id)), query)
            .await
    }

    /// `GET /automations/:id/results` - what the automation did in a
    /// period. `period` is `"7d"`, `"30d"` (default) or `"all"`; the days
    /// are counted in `time_zone` (an IANA name, default UTC; an unknown
    /// zone falls back to UTC). Requires the `automations:read` scope;
    /// `404 not_found` when the automation is not in the key's workspace,
    /// `400 validation_error` for another `period`.
    ///
    /// The answer is `{"data": {...}}` with `period`, `from` and `to` (ISO
    /// 8601; `from` is now minus 7 or 30 days, or the automation's creation
    /// for `"all"`), `unit` (`"day"`, or `"week"` for `"all"`: each bucket
    /// starts on a Monday), `time_zone` (the zone used), `steps` (counts over
    /// the events created in the period: `commented` every matched comment
    /// or message, `got_dm` the first answer went out, `tapped` the Follow
    /// first or tap step button tapped, `got_link` the link went out after
    /// that tap, `followed`, `linked` answers with a counted link button,
    /// `clicked` those buttons tapped, `follow_ups` follow-ups sent,
    /// `follow_up_clicked` follow-up buttons tapped, `answered` people who
    /// wrote back within 7 days, `variants` matches on another form of a
    /// keyword, `public_replies`), `comments` (comments on the automation's
    /// posts in the period, or null without a comment trigger), `not_sent`
    /// (`[{"label", "outcome": "skipped" | "failed", "count"}]`, why people
    /// got no DM, most first), `series` (`[{"day": "YYYY-MM-DD", "sent",
    /// "clicked", "commented", "answered", "not_sent", "tapped", "got_link",
    /// "follow_ups"}]`, every day of the period, per week from Monday for
    /// `"all"`: `sent` by the send time, `clicked` by the tap's time,
    /// `answered` by the time of the first message back, the rest by the
    /// time of the comment or message) and `posts` (`[{"post_id", "day",
    /// "platform": "instagram" | "facebook", "kind", "title",
    /// "thumbnail"}]`, the posts that went live through OmniSocials on the
    /// automation's channel in the period, at most 9, oldest first; empty on
    /// X and without a comment trigger; `thumbnail` may be null).
    pub async fn results(
        &self,
        id: &str,
        params: AutomationResultsParams,
    ) -> Result<Value, Error> {
        let mut query = Vec::new();
        if let Some(period) = params.period {
            query.push(("period", period));
        }
        if let Some(time_zone) = params.time_zone {
            query.push(("time_zone", time_zone));
        }
        self.client
            .get(&format!("/automations/{}/results", encode_path_segment(id)), query)
            .await
    }

    /// `GET /automations/:id/events/:event_id/story` - one person's whole
    /// story with the automation: what they commented or wrote, the post the
    /// comment is on, the DM the automation sends, and the DM conversation
    /// with them after it. Take `event_id` from [`Self::list_events`]
    /// (`filter` `"clicked"` or `"answered"` lists the people who tapped or
    /// wrote back). Requires the `automations:read` scope;
    /// `400 validation_error` when `event_id` is not digits, `404 not_found`
    /// when the automation is not in the key's workspace or the event is not
    /// one of its events.
    ///
    /// The answer is `{"data": {...}}` with `event_id`, `event` (the same
    /// object as one row of [`Self::list_events`]), `kind` (`"comment"`,
    /// `"dm"` or `"story_reply"`), `said` (the comment or message, 1000
    /// characters), `post` (`{"caption", "thumbnail"}`, the post the comment
    /// is on, or null for a DM or story reply or when the inbox has no
    /// copy), `dm` (`{"text", "button"}`: the automation's current DM text
    /// and button label) and `messages` (`[{"id", "direction": "incoming" |
    /// "outgoing", "text", "at", "automation"}]`, the DM conversation from 5
    /// minutes before the comment to 8 days after it, oldest first, at most
    /// 60; `automation` is true when an automation sent it). `messages`, and
    /// `said` for a `dm` or `story_reply`, are null unless the key has the
    /// `inbox:read` scope.
    pub async fn event_story(&self, id: &str, event_id: &str) -> Result<Value, Error> {
        self.client
            .get(
                &format!(
                    "/automations/{}/events/{}/story",
                    encode_path_segment(id),
                    encode_path_segment(event_id)
                ),
                Vec::new(),
            )
            .await
    }
}
