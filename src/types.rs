//! Typed request parameters for the OmniSocials API.
//!
//! Field names match the API's snake_case JSON exactly (ported from the
//! canonical MCP client, `mcp-server/src/client.ts`). Every `Option` field is
//! skipped when `None`, so `..Default::default()` produces minimal bodies.
//!
//! Deep platform-specific option blocks (`instagram`, `youtube`, `x`, ...)
//! are [`serde_json::Value`] passthrough on purpose; build them with
//! [`serde_json::json!`].

use std::collections::HashMap;

use serde::Serialize;
use serde_json::Value;

use crate::tag_params::TagRef;

// ─── Shared shapes ───────────────────────────────────────────────────────────

/// Post caption: either a single string used everywhere, or a per-platform
/// map with a `default` key (e.g. `{"default": "...", "x": "..."}`).
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum Content {
    /// One caption for every platform.
    Text(String),
    /// Per-platform captions; include a `default` key as the fallback.
    PerPlatform(HashMap<String, String>),
}

impl Default for Content {
    fn default() -> Self {
        Content::Text(String::new())
    }
}

impl From<&str> for Content {
    fn from(value: &str) -> Self {
        Content::Text(value.to_owned())
    }
}

impl From<String> for Content {
    fn from(value: String) -> Self {
        Content::Text(value)
    }
}

impl From<HashMap<String, String>> for Content {
    fn from(value: HashMap<String, String>) -> Self {
        Content::PerPlatform(value)
    }
}

/// One media entry, optionally carrying alt text (accessibility description,
/// max 1500 chars). Alt text is delivered to Mastodon (media description),
/// Bluesky (embed alt), X (photo/GIF media metadata), Pinterest (pin alt_text
/// fallback), Instagram (images), and LinkedIn (images). Plain and
/// alt-carrying entries can be mixed in the same list.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum MediaEntry {
    /// A plain public URL (in `media_urls`) or Media Library id (in `media_ids`).
    Plain(String),
    /// A public URL plus alt text; serializes as `{"url": ..., "alt": ...}`.
    /// Use in `media_urls`.
    Url {
        /// The public media URL.
        url: String,
        /// Alt text / accessibility description (max 1500 chars).
        #[serde(skip_serializing_if = "Option::is_none")]
        alt: Option<String>,
    },
    /// A Media Library id plus alt text; serializes as `{"id": ..., "alt": ...}`.
    /// Use in `media_ids`.
    Id {
        /// The Media Library id.
        id: String,
        /// Alt text / accessibility description (max 1500 chars).
        #[serde(skip_serializing_if = "Option::is_none")]
        alt: Option<String>,
    },
}

impl From<&str> for MediaEntry {
    fn from(value: &str) -> Self {
        MediaEntry::Plain(value.to_owned())
    }
}

impl From<String> for MediaEntry {
    fn from(value: String) -> Self {
        MediaEntry::Plain(value)
    }
}

/// Media attachments: either a list shared by all platforms, or a
/// per-platform map (e.g. `{"instagram": ["id1"], "x": ["id2"]}`). The
/// `*Entries` variants accept [`MediaEntry`] values for per-media alt text.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum MediaRefs {
    /// The same media for every platform.
    Shared(Vec<String>),
    /// Per-platform media lists.
    PerPlatform(HashMap<String, Vec<String>>),
    /// The same media for every platform, with optional per-media alt text.
    SharedEntries(Vec<MediaEntry>),
    /// Per-platform media lists with optional per-media alt text.
    PerPlatformEntries(HashMap<String, Vec<MediaEntry>>),
}

impl From<Vec<String>> for MediaRefs {
    fn from(value: Vec<String>) -> Self {
        MediaRefs::Shared(value)
    }
}

impl From<Vec<&str>> for MediaRefs {
    fn from(value: Vec<&str>) -> Self {
        MediaRefs::Shared(value.into_iter().map(str::to_owned).collect())
    }
}

impl From<HashMap<String, Vec<String>>> for MediaRefs {
    fn from(value: HashMap<String, Vec<String>>) -> Self {
        MediaRefs::PerPlatform(value)
    }
}

impl From<Vec<MediaEntry>> for MediaRefs {
    fn from(value: Vec<MediaEntry>) -> Self {
        MediaRefs::SharedEntries(value)
    }
}

impl From<HashMap<String, Vec<MediaEntry>>> for MediaRefs {
    fn from(value: HashMap<String, Vec<MediaEntry>>) -> Self {
        MediaRefs::PerPlatformEntries(value)
    }
}

/// An Instagram user tag positioned on an image.
#[derive(Debug, Clone, Serialize)]
pub struct UserTag {
    /// Instagram username to tag (without the `@`).
    pub username: String,
    /// Horizontal position, 0.0 (left) to 1.0 (right).
    pub x: f64,
    /// Vertical position, 0.0 (top) to 1.0 (bottom).
    pub y: f64,
    /// Which carousel image to tag (0-based). Omit for single images.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_index: Option<u32>,
}

// ─── Posts ───────────────────────────────────────────────────────────────────

/// Body for `POST /posts/create` and `POST /posts/create-and-publish`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreatePostParams {
    /// Caption. Either a single string or a per-platform map with a `default` key.
    pub content: Content,
    /// Platform identifiers, e.g. `["instagram", "linkedin", "x"]`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<Vec<String>>,
    /// ISO 8601 datetime. Omit to create a draft. Ignored by
    /// `create_and_publish` (which publishes immediately).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_at: Option<String>,
    /// Media Library ids, either shared or a per-platform map. Use
    /// [`MediaEntry::Id`] entries for per-media alt text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_ids: Option<MediaRefs>,
    /// Public media URLs, either shared or a per-platform map. Use
    /// [`MediaEntry::Url`] entries for per-media alt text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_urls: Option<MediaRefs>,
    /// Post type, e.g. `"post"`, `"story"`, `"reel"`.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Free-form source label for where the post came from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Link to attach (platforms with link previews).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_url: Option<String>,
    /// Title for the attached link preview.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_title: Option<String>,
    /// Description for the attached link preview.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_description: Option<String>,
    /// Thumbnail URL for the attached link preview.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_thumbnail_url: Option<String>,
    /// Instagram location tag (a Facebook Place id; see `locations().search`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<String>,
    /// Instagram collaborator usernames.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collaborators: Option<Vec<String>>,
    /// Instagram user tags positioned on the image(s).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_tags: Option<Vec<UserTag>>,
    /// Name of a saved hashtag set (case-insensitive). Applies the set once
    /// at create time; tags already in a caption are skipped; Instagram's
    /// 30-hashtag cap returns error code `hashtag_limit_exceeded`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hashtag_set: Option<String>,
    /// Id of a saved hashtag set to apply at create time (see `hashtag_set`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hashtag_set_id: Option<String>,
    /// Where the hashtags go: `"caption_append"` (default) or
    /// `"first_comment"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hashtag_placement: Option<String>,
    /// Restrict the hashtags to a subset of `channels`. Omit for all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hashtag_platforms: Option<Vec<String>>,
    /// The post's tags: tag ids or names (`vec!["Question".into(),
    /// 14.into()]`). A name matches case-insensitively; a name that does not
    /// exist yet becomes a tag of the workspace. At most 20. Tags never go
    /// to a platform.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<TagRef>>,
    /// Route the post through a saved approval workflow (id from
    /// `client.approval_workflows().list()`). The post is created as
    /// `in_approval` (`approval_status: "pending"`) instead of `scheduled`;
    /// its approvers are notified and it publishes at `scheduled_at` once the
    /// last step approves (dashboard, or `posts().approve`). Requires
    /// `scheduled_at`; not allowed with `publish_now`. Errors:
    /// `404 workflow_not_found`, `400 validation_error`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approval_workflow_id: Option<String>,
    /// Planned draft. With `scheduled_at`, the post is stored as `draft` and
    /// keeps that time: it shows on the dashboard calendar at that slot with
    /// a dashed outline, the scheduler never publishes it, and a person
    /// schedules it from the composer (or you do with `posts().update` and
    /// `draft: Some(false)`). Use it when an agent proposes a slot that a
    /// human should confirm. Not allowed with `publish_now` or
    /// `approval_workflow_id` (`400 validation_error`). Without
    /// `scheduled_at` it changes nothing: that post is a draft already.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft: Option<bool>,
    /// Image fit per channel for feed images whose ratio is outside what a
    /// channel shows uncropped, keyed by platform id (`"instagram"`,
    /// `"pinterest"`, ...), each `"auto"`, `"crop"` or `"keep"`. `auto`
    /// (default): Instagram crops a tall or wide image to 4:5 / 1.91:1
    /// around the subject (Instagram cuts it to that window anyway and Meta
    /// cannot boost a feed post outside it); Pinterest keeps a Pin taller
    /// than 2:3 and reports it. `crop` / `keep` force it per channel.
    /// Decisions come back in the response's `warnings` with code
    /// `image_fit`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_fit: Option<HashMap<String, String>>,
    /// Comment-to-DM automation bound to this post (Instagram or Facebook
    /// must be in `channels`): a keyword in a comment is answered with a DM,
    /// once per person, with an optional public reply under the comment.
    /// E.g. `json!({"trigger": {"keywords": ["guide"], "match": "word"},
    /// "actions": {"dm": {"text": "..."}, "public_reply": {"enabled": true,
    /// "variations": ["..."]}}, "limits": {"max_sends": 500}, "platforms":
    /// ["instagram", "facebook"]})` (see [`CreateAutomationParams`] for the
    /// fields, also `actions.follow_gate`, Follow first, which applies to the
    /// Instagram automation only, and `actions.follow_up`, the follow-up,
    /// which applies to both). `platforms` makes one automation per
    /// listed channel; each
    /// must be a channel of the post. Without it: Instagram when the post
    /// goes there, else Facebook. Needs the `automations:write` scope on the
    /// key (`403 insufficient_scope`, checked before anything else); a bad
    /// object is a `400 validation_error` whose message starts with
    /// `comment_dm_automation: `. The response then carries
    /// `data.comment_dm_automation` (the first automation, with `post`
    /// null, plus `platforms` and `automations`, one `id` / `platform` /
    /// `status` per channel); each starts listening once the post is live
    /// on its channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment_dm_automation: Option<Value>,
    /// Pinterest options (e.g. `json!({"board_id": "...", "title": "..."})`).
    /// `product_tags` tags products on the Pin: up to 24 product Pins of the
    /// connected Pinterest account, each as a Pin id string (see
    /// `client.pinterest().list_products`) or a Pin link. Products of other
    /// merchants cannot be tagged. The tags are added right after the Pin is
    /// published; a product Pinterest refuses never fails the post, and the
    /// post's `pinterest` block then carries `product_tags_result`
    /// (`requested`, `tagged`, `skipped`, `error`). More than 24 entries or
    /// an invalid entry returns `400 validation_error`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinterest: Option<Value>,
    /// YouTube options (e.g. `json!({"title": "...", "privacy": "public"})`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub youtube: Option<Value>,
    /// Instagram options (e.g. `json!({"share_to_feed": true})`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instagram: Option<Value>,
    /// Facebook options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facebook: Option<Value>,
    /// LinkedIn personal-profile options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linkedin: Option<Value>,
    /// LinkedIn company-page options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linkedin_page: Option<Value>,
    /// TikTok options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tiktok: Option<Value>,
    /// X (Twitter) options. Provide 2-25 `thread_parts` (each with `text`,
    /// max 280 chars — 25,000 for Premium/Premium+ accounts — and optional
    /// `media_ids`/`media_urls`, max 4) to publish a thread; also supports
    /// `reply_settings`, `paid_partnership`, `made_with_ai`. Thread-part
    /// media entries accept `{"url"|"id": ..., "alt": ...}` objects for
    /// per-media alt text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<Value>,
    /// Bluesky options. Same `thread_parts` shape as `x` (300 chars per part).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bluesky: Option<Value>,
    /// Mastodon options. Same `thread_parts` shape as `x` (500 chars per part).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mastodon: Option<Value>,
    /// Threads (Meta) options. Same `thread_parts` shape as `x` (2-25 parts,
    /// 500 chars per part, up to 20 media per part; parts after the first
    /// publish as replies to the previous part, and the Threads caption is
    /// taken from part 1). Also accepts `location_id`: a Threads location id
    /// from [`crate::resources::Locations::search_with`] with platform
    /// `"threads"` (on a multi-part thread the tag is applied to part 1), or
    /// alternatively `location`: an object `{id, name?, address?, city?,
    /// country?}` to store display fields along with the id (`location_id`
    /// wins when both are given). Threads location tagging is currently
    /// rolling out; until Meta approves the permissions it is disabled on
    /// production and calls return a clear error. `topic_tag` sets the topic
    /// of the post, for example `"Build in public"` (1 to 50 characters, no
    /// period and no ampersand; on a multi-part thread it goes on part 1;
    /// `null` on update removes it).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threads: Option<Value>,
    /// Google Business options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub google_business: Option<Value>,
    /// Telegram options (the connected channel or group, posted by the
    /// OmniSocials bot), e.g. `json!({"silent": true, "pin": true,
    /// "buttons": [{"text": "Shop", "url": "https://..."}]})`. Keys:
    /// `silent`, `link_preview`, `pin`, `protect_content`, `spoiler`,
    /// `caption_above_media`, up to 3 `buttons` (not on an album or a poll),
    /// a native `poll` (`{"options": [...], "open_period": 3600, "multiple":
    /// true}`: 2 to 12 options of up to 100 chars; the post text is the
    /// question, max 300 chars, no media) and `first_comment`. Text up to
    /// 4,096 chars; with media, text over 1,024 chars is sent as a reply
    /// under the media. No Stories.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telegram: Option<Value>,
    /// Discord options (one Discord channel, posted through its incoming
    /// webhook with the webhook's name and picture), e.g.
    /// `json!({"silent": true, "buttons": [{"text": "Notes", "url":
    /// "https://..."}]})`. Keys: `silent`, `link_preview` (default on),
    /// `allow_mentions` (default off: mentions show as text and ping nobody),
    /// `spoiler`, `thread_name` (the post title in a forum or media channel,
    /// 1 to 100 chars), up to 5 `buttons` (1 to 80 chars, https:// or
    /// http://, one row, not with a poll) and a native `poll`
    /// (`{"options": [...], "duration_hours": 24, "multiple": true}`: 2 to 10
    /// options of up to 55 chars, 1 to 768 hours; the post text is the
    /// question, max 300 chars, no media and no buttons). Text up to 2,000
    /// chars; up to 10 images, GIFs and videos per message, a video or GIF
    /// over 20 MB is sent as a link in the text. No Stories.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discord: Option<Value>,
    /// Non-sponsored LinkedIn poll (e.g. `json!({"question": "...",
    /// "options": ["A", "B"], "duration": "ONE_DAY"})`). Question max 140
    /// chars; 2-4 `options`, each max 30 chars; `duration` one of
    /// `"ONE_DAY"`, `"THREE_DAYS"`, `"SEVEN_DAYS"`, `"FOURTEEN_DAYS"`.
    /// Mutually exclusive with media and a link share on the same post.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linkedin_poll: Option<Value>,
    /// Video thumbnail for a post whose media is one video, e.g.
    /// `json!({"type": "frame", "thumb_offset": 3000})` or
    /// `json!({"type": "custom", "cover_url": "https://..."})`, plus an
    /// optional `"overrides"` map keyed by platform id. Applied on
    /// Instagram, Facebook, LinkedIn, TikTok (frame only), Pinterest and
    /// YouTube Shorts (shown on Shorts only on channels where YouTube has
    /// enabled custom Shorts thumbnails).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_cover: Option<Value>,
}

/// Body for `PATCH /posts/:id`.
///
/// For `x`, `bluesky`, `mastodon`, and `threads`: passing `"thread_parts": null` inside
/// the value explicitly clears thread mode (reverts to a single post), while
/// omitting the field leaves the existing thread untouched.
///
/// For `linkedin_poll`: passing `json!(null)` as the field's own value
/// explicitly clears the poll (reverts to a normal post), while omitting the
/// field leaves the existing poll untouched.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdatePostParams {
    /// New caption. Either a single string or a per-platform map.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Content>,
    /// New ISO 8601 schedule time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_at: Option<String>,
    /// Planned-draft switch. `Some(false)` without `scheduled_at` schedules
    /// a draft at the time it already carries (`400 validation_error` when
    /// it has none or it is in the past). `Some(true)` without
    /// `scheduled_at` unschedules a scheduled post: it keeps its time and
    /// stays on the calendar as a dashed draft, nothing publishes; a post
    /// waiting for approval leaves its workflow. `Some(true)` with
    /// `scheduled_at` moves the time and keeps (or makes) the post a draft.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft: Option<bool>,
    /// Image fit per channel (same shape as [`CreatePostParams::media_fit`]).
    /// On update, `media_fit` alone re-decides the stored images (`keep`
    /// gives the original back). Decisions come back in the response's
    /// `warnings` with code `image_fit`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_fit: Option<HashMap<String, String>>,
    /// Replaces the post's comment-to-DM automations (same shape as
    /// [`CreatePostParams::comment_dm_automation`]; a channel no longer in
    /// `platforms` loses its automation). `json!(null)` removes them all;
    /// omit to leave them untouched. An `actions` without `follow_up` keeps
    /// the stored follow-up. Needs the `automations:write` scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment_dm_automation: Option<Value>,
    /// Replaces the post's tags (ids or names, a new name becomes a tag).
    /// `Some(None)` sends JSON `null` and `Some(Some(vec![]))` sends `[]`:
    /// both remove every tag. `None` leaves them untouched. An update that
    /// sets only `tags` works on every post, published ones included.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Option<Vec<TagRef>>>,
    /// New platform identifiers list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<Vec<String>>,
    /// New Media Library ids, either shared or a per-platform map. Use
    /// [`MediaEntry::Id`] entries for per-media alt text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_ids: Option<MediaRefs>,
    /// New public media URLs, either shared or a per-platform map. Use
    /// [`MediaEntry::Url`] entries for per-media alt text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_urls: Option<MediaRefs>,
    /// Post type, e.g. `"post"`, `"story"`, `"reel"`.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Link card (LinkedIn / Facebook text posts), as on create.
    /// `Some(Some(url))` (http or https) sets it: the same URL as stored
    /// keeps the stored title, description and thumbnail; another URL
    /// starts a new card with only this request's link fields. `Some(None)`
    /// sends JSON `null` and removes the card (as does `""`). `None` leaves
    /// it untouched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_url: Option<Option<String>>,
    /// Title of the link card: `Some(Some(..))` sets it, `Some(None)` (or
    /// `""`) clears it, `None` leaves it. Without `link_url` it changes the
    /// stored card (a post without a card answers 400).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_title: Option<Option<String>>,
    /// Description of the link card; same rules as `link_title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_description: Option<Option<String>>,
    /// Thumbnail of the link card; same rules as `link_title`. Must be http
    /// or https: unlike create, which drops a bad thumbnail, an update
    /// answers 400.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_thumbnail_url: Option<Option<String>>,
    /// Instagram location tag (a Facebook Place id; see `locations().search`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<String>,
    /// Instagram collaborator usernames.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collaborators: Option<Vec<String>>,
    /// Instagram user tags positioned on the image(s).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_tags: Option<Vec<UserTag>>,
    /// Pinterest options. Replaces the stored Pinterest options wholesale,
    /// so leave `product_tags` out (or send `[]`) to remove the product tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinterest: Option<Value>,
    /// YouTube options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub youtube: Option<Value>,
    /// Instagram options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instagram: Option<Value>,
    /// Facebook options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facebook: Option<Value>,
    /// LinkedIn personal-profile options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linkedin: Option<Value>,
    /// LinkedIn company-page options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linkedin_page: Option<Value>,
    /// TikTok options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tiktok: Option<Value>,
    /// `json!({"thread_parts": null})` clears thread mode; omit to leave it untouched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<Value>,
    /// `json!({"thread_parts": null})` clears thread mode; omit to leave it untouched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bluesky: Option<Value>,
    /// `json!({"thread_parts": null})` clears thread mode; omit to leave it untouched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mastodon: Option<Value>,
    /// `json!({"thread_parts": null})` clears thread mode,
    /// `json!({"location_id": null})` (or `json!({"location": null})`) clears
    /// the Threads location tag and `json!({"topic_tag": null})` removes the
    /// topic; omit a field to leave it untouched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threads: Option<Value>,
    /// Google Business options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub google_business: Option<Value>,
    /// Telegram options (see [`CreatePostParams::telegram`] for the keys).
    /// Every key merges into the stored options; a key set to `null` removes
    /// it (e.g. `json!({"poll": null})`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telegram: Option<Value>,
    /// Discord options (see [`CreatePostParams::discord`] for the keys).
    /// Every key merges into the stored options; a key set to `null` removes
    /// it (e.g. `json!({"poll": null})`), and `Some(json!(null))` removes
    /// every Discord option. Omit to leave them untouched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discord: Option<Value>,
    /// Non-sponsored LinkedIn poll (see [`CreatePostParams::linkedin_poll`]
    /// for the shape). `Some(Value::Null)` (i.e. `json!(null)`) explicitly
    /// clears the poll, reverting the post to normal; omitting the field
    /// leaves the existing poll untouched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linkedin_poll: Option<Value>,
    /// Replaces the stored video cover wholesale (see
    /// [`CreatePostParams::video_cover`]). `json!(null)` removes it; omit to
    /// leave it untouched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_cover: Option<Value>,
}

/// Query for `GET /posts`.
#[derive(Debug, Clone, Default)]
pub struct ListPostsParams {
    /// Filter by status: `"draft"`, `"in_approval"`, `"scheduled"`, `"posting"`,
    /// `"published"`, `"failed"`, `"warning"`. `"in_approval"` = waiting for a
    /// reviewer in an approval workflow.
    pub status: Option<String>,
    /// Max items to return (default 20, max 100).
    pub limit: Option<u32>,
    /// Items to skip (default 0).
    pub offset: Option<u32>,
    /// Only posts whose `schedule_at` is on or after this moment (for a post
    /// sent at once: when it was sent). `"YYYY-MM-DD"` (a UTC day),
    /// `"YYYY-MM"` (a month) or an ISO 8601 datetime. With a range the posts
    /// come in calendar order (earliest first).
    pub start_date: Option<String>,
    /// Only posts whose `schedule_at` is on or before this moment
    /// (inclusive). Same formats as `start_date`.
    pub end_date: Option<String>,
    /// Only posts with this tag: a tag id or name. Comma separate several
    /// to match posts with any of them. An unknown tag answers 404
    /// `tag_not_found`.
    pub tag: Option<String>,
}

/// Body for `POST /posts/:id/approve`
/// (see [`crate::resources::Posts::approve_with`]).
#[derive(Debug, Clone, Default, Serialize)]
pub struct ApprovePostParams {
    /// The workflow step you reviewed: `current_step` of
    /// [`crate::resources::Posts::get_approval`]. When the review is on
    /// another step now, nothing is approved and the answer is `409
    /// step_changed` with `error.current_step_order`. A whole number from 1,
    /// else `400 validation_error`. `None` acts on whatever step is current.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_order: Option<u32>,
}

/// Body for `POST /posts/:id/reject`
/// (see [`crate::resources::Posts::reject_with`]).
#[derive(Debug, Clone, Default, Serialize)]
pub struct RejectPostParams {
    /// Reason shown in the post's review thread (max 2000 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// The workflow step you reviewed, as on [`ApprovePostParams`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_order: Option<u32>,
}

/// Query for `GET /posts/recent-platform`.
#[derive(Debug, Clone, Default)]
pub struct RecentPlatformPostsParams {
    /// Max posts per platform.
    pub limit: Option<u32>,
    /// Platforms to fetch, e.g. `["instagram", "x"]`. Omit for all connected.
    pub platforms: Option<Vec<String>>,
}

// ─── Media ───────────────────────────────────────────────────────────────────

/// Query for `GET /media`.
#[derive(Debug, Clone, Default)]
pub struct ListMediaParams {
    /// Max items to return (default 20, max 100).
    pub limit: Option<u32>,
    /// Items to skip (default 0).
    pub offset: Option<u32>,
    /// Free-text search over name + filename.
    pub search: Option<String>,
    /// Filter by folder. Use `"root"` (or `"null"`) for unfiled items.
    pub folder_id: Option<String>,
}

/// Multipart body for `POST /media/upload` (max 50MB for images, 100MB
/// request cap overall; use `upload_from_url` or `create_upload_url` for
/// larger videos, up to 1GB).
#[derive(Debug, Clone, Default)]
pub struct UploadMediaParams {
    /// The raw file bytes.
    pub file: Vec<u8>,
    /// Filename sent with the multipart part (the extension matters).
    pub filename: String,
    /// Optional human-readable label so the asset is findable by name later.
    pub name: Option<String>,
    /// Folder name to file the asset under (created at top level if missing).
    pub folder: Option<String>,
    /// Id of an existing folder to file the asset under.
    pub folder_id: Option<String>,
    /// PDF uploads only: `"slides"` (default, one image item per page) or
    /// `"document"` (one item whose single id in `media_ids` expands into
    /// every page).
    pub pdf_mode: Option<String>,
}

/// Body for `POST /media/upload-from-url`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UploadMediaFromUrlParams {
    /// Publicly accessible http(s) URL. Files up to 1GB are supported.
    pub url: String,
    /// Filename override (the extension matters); inferred from the URL when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// Optional human-readable label so the asset is findable by name later.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Folder name to file the asset under (created at top level if missing).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    /// Id of an existing folder to file the asset under.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder_id: Option<String>,
    /// PDF uploads only: `"slides"` (default) or `"document"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pdf_mode: Option<String>,
}

/// Body for `POST /media/upload-from-base64`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UploadMediaFromBase64Params {
    /// Base64-encoded file data (without a data URI prefix).
    pub data: String,
    /// MIME type, e.g. `"image/jpeg"`, `"image/png"`, `"application/pdf"`.
    pub mime_type: String,
    /// Filename to store (the extension matters); derived from the MIME type when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// Optional human-readable label so the asset is findable by name later.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Folder name to file the asset under (created at top level if missing).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    /// Id of an existing folder to file the asset under.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder_id: Option<String>,
    /// PDF uploads only: `"slides"` (default) or `"document"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pdf_mode: Option<String>,
}

/// Body for `POST /media/check`. Provide one of: a public `url`, an existing
/// `media_id`, or `size_bytes` + `mime`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CheckMediaParams {
    /// Public URL of the file to preflight.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Id of an already-uploaded Library item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_id: Option<String>,
    /// Raw size in bytes (pair with `mime`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<u64>,
    /// MIME type (pair with `size_bytes`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime: Option<String>,
}

/// Body for `PATCH /media/:id`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateMediaParams {
    /// Human-readable label. Send an empty string to clear it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `Some(Some(id))` moves into that folder, `Some(None)` sends JSON
    /// `null` (move to the root, "All media"), `None` leaves it untouched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder_id: Option<Option<String>>,
}

// ─── Folders ─────────────────────────────────────────────────────────────────

/// Body for `POST /folders`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateFolderParams {
    /// Folder name.
    pub name: String,
    /// Parent folder id, for a nested folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
}

/// Body for `PATCH /folders/:id`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateFolderParams {
    /// New folder name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `Some(Some(id))` moves under that folder, `Some(None)` sends JSON
    /// `null` (move to the top level), `None` leaves it untouched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Option<String>>,
}

// ─── Hashtag sets ────────────────────────────────────────────────────────────

/// The tags of a hashtag set: a list of tags, or one string of tags.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum Hashtags {
    /// Individual tags.
    List(Vec<String>),
    /// One string of tags, e.g. `"#a #b"` or `"a, b"`.
    Text(String),
}

impl Default for Hashtags {
    fn default() -> Self {
        Hashtags::List(Vec::new())
    }
}

impl From<Vec<String>> for Hashtags {
    fn from(value: Vec<String>) -> Self {
        Hashtags::List(value)
    }
}

impl From<Vec<&str>> for Hashtags {
    fn from(value: Vec<&str>) -> Self {
        Hashtags::List(value.into_iter().map(str::to_owned).collect())
    }
}

impl From<&str> for Hashtags {
    fn from(value: &str) -> Self {
        Hashtags::Text(value.to_owned())
    }
}

impl From<String> for Hashtags {
    fn from(value: String) -> Self {
        Hashtags::Text(value)
    }
}

/// Body for `POST /hashtag-sets`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateHashtagSetParams {
    /// Set name; posts match it case-insensitively via
    /// [`CreatePostParams::hashtag_set`].
    pub name: String,
    /// The tags: a list, or one string of tags.
    pub hashtags: Hashtags,
}

/// Body for `PATCH /hashtag-sets/:id`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateHashtagSetParams {
    /// New set name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Replaces the FULL hashtag list: a list, or one string of tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hashtags: Option<Hashtags>,
}

// ─── Calendar notes and manual posts ─────────────────────────────────────────

/// Query for `GET /calendar/notes`
/// (see [`crate::resources::CalendarNotes::list`]). Every field is optional.
#[derive(Debug, Clone, Default)]
pub struct ListCalendarNotesParams {
    /// First day (YYYY-MM-DD). Default: today in `timezone`.
    pub start_date: Option<String>,
    /// Last day (YYYY-MM-DD). Default: 30 days after `start_date`; at most
    /// 366 days.
    pub end_date: Option<String>,
    /// `"note"` or `"manual_post"`.
    pub kind: Option<String>,
    /// Manual posts in this state only: `"planned"`, `"due"` (what still
    /// waits to be posted) or `"posted"`.
    pub state: Option<String>,
    /// IANA time zone of the days and times, e.g. `"Europe/Amsterdam"`.
    /// Default: the person's OmniSocials setting, else UTC.
    pub timezone: Option<String>,
}

/// Body for `POST /calendar/notes`. `title` and `date` are required.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateCalendarNoteParams {
    /// `"note"` (default) or `"manual_post"`: a post the team makes by hand
    /// in a network's own app. OmniSocials never publishes a manual post.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The note's title, or what to post (at most 100 characters).
    pub title: String,
    /// The day (YYYY-MM-DD).
    pub date: String,
    /// Manual posts: the time (HH:MM, 24 hours) in `timezone`. Leave it out
    /// for the day only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    /// IANA time zone of `time`. Default: the person's OmniSocials setting,
    /// else UTC.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Manual posts (required there): 1 to 6 of instagram, facebook, tiktok,
    /// youtube, linkedin, linkedin_page, x, threads, pinterest, bluesky,
    /// mastodon, google_business, telegram, discord, whatsapp, snapchat,
    /// reddit, tumblr, wordpress, slack, whop, other.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<Vec<String>>,
    /// Manual posts: the format, e.g. `"Story with a poll"` (at most 60
    /// characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// Details (at most 500 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Manual posts: a notice in the maker's bell at the time. Default
    /// `true` when there is a time; needs a time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remind: Option<bool>,
    /// Notes: the paper colour (#RRGGBB), default `#FFE895`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

/// Body for `PATCH /calendar/notes/:id`. Send at least one field; `kind`
/// cannot change (`400 invalid_kind`). `None` leaves a field untouched; for
/// `description`, `time`, `format`, `color` and `posted_url`, `Some(None)`
/// sends JSON `null` and clears it (`color` gets the default #FFE895 back).
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateCalendarNoteParams {
    /// New title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Details: `Some(Some(..))` sets, `Some(None)` clears.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<Option<String>>,
    /// Moves it to another day (YYYY-MM-DD); a manual post keeps its time of
    /// day in `timezone`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// Manual posts: `Some(Some("HH:MM"))` sets a new time (the bell rings
    /// again), `Some(None)` makes it day-only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<Option<String>>,
    /// IANA time zone of `date` and `time`. It only reads the time and a
    /// move: send it with `time` or `date` (alone it answers `400 no_fields`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Manual posts: the full new list of networks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<Vec<String>>,
    /// Manual posts: `Some(Some(..))` sets the format, `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<Option<String>>,
    /// Manual posts: turn the bell at the time on or off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remind: Option<bool>,
    /// Notes: `Some(Some("#RRGGBB"))` sets the paper colour, `Some(None)`
    /// puts the default #FFE895 back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Option<String>>,
    /// Manual posts: `Some(true)` marks it as posted now (a second `true`
    /// changes nothing), `Some(false)` undoes it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub posted: Option<bool>,
    /// Manual posts: the https link to the live post, with `posted:
    /// Some(true)` or on a posted one. `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub posted_url: Option<Option<String>>,
}

// ─── Analytics ───────────────────────────────────────────────────────────────

/// Query for `GET /analytics/overview`.
///
/// The overview counts the posts published in the period, each with its
/// latest numbers, on the calendar days of `timezone`. `"30d"` is today and
/// the 29 days before it. A range longer than 731 days is a 400
/// `invalid_date_range`.
#[derive(Debug, Clone, Default)]
pub struct AnalyticsOverviewParams {
    /// Named period, e.g. `"7d"`, `"30d"`, `"90d"`.
    pub period: Option<String>,
    /// ISO date (YYYY-MM-DD); use with `end_date` instead of `period`.
    pub start_date: Option<String>,
    /// ISO date (YYYY-MM-DD); use with `start_date` instead of `period`.
    pub end_date: Option<String>,
    /// Only the post numbers of the posts with this tag: a tag id or name,
    /// comma separated for any of several. Account numbers stay those of
    /// the whole account. A tag filter leaves posts made outside
    /// OmniSocials out.
    pub tag: Option<String>,
    /// IANA time zone whose calendar days the period uses, e.g.
    /// `"Europe/Amsterdam"`. Default: the workspace's time zone, else UTC.
    /// An unknown name is a 400 `invalid_timezone`.
    pub timezone: Option<String>,
    /// Count posts made outside OmniSocials (default `true`). `Some(false)`
    /// counts only posts made in OmniSocials.
    pub include_outside_posts: Option<bool>,
}

/// Query for `GET /analytics/accounts`.
#[derive(Debug, Clone, Default)]
pub struct AccountAnalyticsParams {
    /// Restrict to one platform, e.g. `"instagram"`.
    pub platform: Option<String>,
    /// ISO date (YYYY-MM-DD) to fetch a specific day's snapshot.
    pub date: Option<String>,
}

/// Query for `GET /analytics/best-times`.
#[derive(Debug, Clone, Default)]
pub struct BestTimesParams {
    /// Platform identifier, e.g. `"instagram"`. Required.
    pub platform: String,
    /// IANA timezone for the returned slots, e.g. `"Europe/Amsterdam"`.
    pub timezone: Option<String>,
}

// ─── Locations ───────────────────────────────────────────────────────────────

/// Query for `GET /locations/search`
/// (see [`crate::resources::Locations::search_with`]).
///
/// Pass either `q` or the `latitude` + `longitude` pair (coordinates are
/// Threads only); neither, both, a `q` under 2 characters, or out-of-range
/// coordinates return a 400 validation error.
#[derive(Debug, Clone, Default)]
pub struct SearchLocationsParams {
    /// Free-text search (min 2 characters).
    pub q: Option<String>,
    /// Location source: `"instagram"` (Facebook Places, the default) or
    /// `"threads"` (Meta's Threads location catalog). The two sources use
    /// different ids.
    pub platform: Option<String>,
    /// Latitude (-90..90). Threads only; pair with `longitude` instead of `q`.
    pub latitude: Option<f64>,
    /// Longitude (-180..180). Threads only; pair with `latitude` instead of `q`.
    pub longitude: Option<f64>,
}

// ─── Pinterest ───────────────────────────────────────────────────────────────

/// Query for `GET /pinterest/products`
/// (see [`crate::resources::Pinterest::list_products`]). Every field is
/// optional.
#[derive(Debug, Clone, Default)]
pub struct ListPinterestProductsParams {
    /// Where to read product Pins from: `"catalog"` (the Pinterest catalog,
    /// needs catalog access) or `"pins"` (the account's own Pins). Default:
    /// `"catalog"` when the connection has catalog access, else `"pins"`.
    pub source: Option<String>,
    /// Catalog source only. A product group `id` from `product_groups`.
    /// Default: the group named "All Products", else the first group.
    pub product_group_id: Option<String>,
    /// Cursor from the previous response's `bookmark`, to get the next page.
    pub bookmark: Option<String>,
    /// Catalog source only. Products per page (1..100, default 25).
    pub page_size: Option<u32>,
}

// ─── Automations (comment-to-DM) ─────────────────────────────────────────────

/// Query for `GET /automations`
/// (see [`crate::resources::Automations::list`]). Every field is optional.
#[derive(Debug, Clone, Default)]
pub struct ListAutomationsParams {
    /// `"active"`, `"paused"` or `"completed"`.
    pub status: Option<String>,
    /// `"instagram"`, `"facebook"` or `"x"`: only that channel's
    /// automations.
    pub platform: Option<String>,
    /// Only the automations bound to this OmniSocials post.
    pub post_id: Option<String>,
}

/// Query for `GET /automations/:id/events`
/// (see [`crate::resources::Automations::list_events`]). Every field is
/// optional.
#[derive(Debug, Clone, Default)]
pub struct ListAutomationEventsParams {
    /// `"sent"`, `"skipped"`, `"failed"`, `"pending"`, `"queued"` (the
    /// answer waits for a free slot under the send cap and goes out as soon
    /// as there is room), `"opted_out"` (the person replied STOP on X) or
    /// `"waiting"` (Follow first: asked to follow, the link goes out after
    /// the follow; or the tap step of a follow-up: the link goes out after
    /// the tap). `"not_sent"` = `skipped` and `failed` together (the people
    /// who got no DM).
    pub outcome: Option<String>,
    /// `"clicked"` (people who tapped the DM's link button) or `"answered"`
    /// (people who wrote back within 7 days of the answer). Combines with
    /// `outcome`, `limit` and `offset`; another value is ignored.
    pub filter: Option<String>,
    /// Events per page, 1 to 100 (default 25).
    pub limit: Option<u32>,
    /// Events to skip.
    pub offset: Option<u32>,
}

/// Query for `GET /automations/:id/results`
/// (see [`crate::resources::Automations::results`]). Every field is
/// optional.
#[derive(Debug, Clone, Default)]
pub struct AutomationResultsParams {
    /// `"7d"`, `"30d"` (default) or `"all"` (since the automation was made).
    /// Another value is a `400 validation_error`.
    pub period: Option<String>,
    /// An IANA time zone such as `"Europe/Amsterdam"` (default UTC): the
    /// days of `series` are counted in it. An unknown zone falls back to
    /// UTC; the answer's `time_zone` says which one was used.
    pub time_zone: Option<String>,
}

/// Body for `POST /automations`
/// (see [`crate::resources::Automations::create`]).
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateAutomationParams {
    /// `"instagram"` (default), `"facebook"` (a Facebook Page; the DM lands
    /// in Messenger) or `"x"` (the X account: `trigger.kinds` `["dm"]` only,
    /// no post fields). `facebook_post_id` implies `"facebook"`. Facebook
    /// has no story replies: `story_reply` in `trigger.kinds` is a
    /// `400 validation_error`. An active X automation needs X DMs on for the
    /// workspace (`409 x_dms_off`; `status` `"paused"` always saves), and
    /// every X answer ends with "Reply STOP to stop automatic messages.".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    /// Name, max 120 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// For scope `post`: an OmniSocials post that goes to the automation's
    /// channel (scheduled or live). One automation per post and platform: a
    /// post that goes to Instagram and Facebook can have one of each. Set at
    /// most one of `post_id`, `instagram_media_id` and `facebook_post_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_id: Option<String>,
    /// For scope `post`: an Instagram post published outside OmniSocials
    /// (numeric Instagram media id).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instagram_media_id: Option<String>,
    /// For scope `post`: a post published on the Facebook Page outside
    /// OmniSocials, as `{page-id}_{post-id}` or the post id alone (the Page
    /// id is put in front). Implies `platform` `"facebook"`. A post of
    /// another Page is a `404 facebook_post_not_found`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facebook_post_id: Option<String>,
    /// `json!({"kinds": ["comment"], "scope": "post", "keywords": ["guide"],
    /// "match": "word"})`: `kinds` one or more of `comment`, `dm`,
    /// `story_reply` (default `["comment"]`; a Facebook Page has `comment`
    /// and `dm` only, X has `dm` only); `scope` `post` (default), `next_post` (the next post
    /// the workspace publishes on the automation's channel) or `any` (every
    /// post); `keywords` up to 20 of 60 characters, required
    /// unless `match` is `any`; `match` `word` (default), `contains` or
    /// `any`. `word`: the keyword as a whole word, in the forms people write
    /// it: capitals, accents and fancy letters, longer letter runs
    /// ("guideee"), one common ending (-s, and -es, -ies, -ie, -y, -ey, -je,
    /// -jes, -tje, -tjes when 4 or more letters stay) and the singular of a
    /// plural keyword (LINKS catches "link"; NEWS does not catch "new").
    /// Never part of another word ("linkedin" does not match "link"), no
    /// typos. `contains` = anywhere in the text, `any` = every message, no
    /// keywords needed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger: Option<Value>,
    /// Required: `json!({"dm": {"text": "..."}})` (max 1000 characters, 640
    /// with a `button`) plus an optional `"public_reply": {"enabled": true,
    /// "variations": [...]}`
    /// (comment kind only, up to 10 variations of 300 characters) and an
    /// optional `"follow_gate": {"enabled": true, "first_message": {"text":
    /// "...", "button": "..."}, "not_following": {"text": "...", "button":
    /// "..."}}`: Follow first, Instagram only. The link (the `dm` text) then
    /// goes out only to people who follow the account: a comment gets the
    /// first message as the private reply, with one button, and a tap checks
    /// the follow; anyone who does not follow yet gets the `not_following`
    /// message with its button, and every later tap checks again. A DM or a
    /// story reply is checked at once. When Instagram gives no answer the
    /// link goes out anyway. Texts hold 640 characters, buttons 20; a text
    /// or button left out is the default. `"enabled": true` on a Facebook or
    /// X automation is a `400 follow_gate_instagram_only`. The response
    /// carries the gate with its texts (null on Facebook and X) and
    /// `stats.followed`.
    ///
    /// An optional `"follow_up": {"enabled": true, "text": "...",
    /// "delay_hours": 23, "button": {"title": "...", "url": "https://..."},
    /// "tap": {"text": "...", "button": "..."}}`: the follow-up, Instagram
    /// and Facebook. It sends one more DM `delay_hours` (1 to 23, default
    /// 23) after the answer (the `dm` text) went out. `text` is required
    /// when it is on (max 1000 characters, 640 with a `button`); `button` is
    /// an optional link button (`title` 1 to 20 characters, `url` an
    /// `https://` or `http://` address of up to 2000; only an `https://`
    /// button counts taps). Meta allows an
    /// automatic message only within 24 hours after the person's last DM,
    /// button tap or quick reply; the comment and the private reply do not
    /// open that window. So on an Instagram comment with Follow first off
    /// the first DM becomes a tap step, a short text with one button
    /// (`tap`, Instagram only, `text` max 640 and `button` max 20
    /// characters; default "Tap the button and I'll send you the link 👇" /
    /// "Send me the link"): the tap sends the link, and until then the event
    /// is `"waiting"` with `follow_gate.mode` `"tap"`. People who never tap
    /// get no link and no follow-up. With Follow first on, its own tap is
    /// the tap; DM and story reply triggers need none. A Facebook comment
    /// answer has no button: only people who answer the DM in Messenger get
    /// the follow-up. `null`, `false` or `{"enabled": false}` turns it off
    /// and keeps the texts. `"enabled": true` on an X automation is a
    /// `400 follow_up_not_supported`. The response carries
    /// `actions.follow_up` (`enabled`, `text`, `delay_hours`, `button` or
    /// null, `tap` filled in on Instagram and null on Facebook; the whole
    /// follow-up is null on X) and `stats.follow_ups_sent` /
    /// `stats.follow_ups_skipped`. The follow-up's `button` counts taps
    /// the same way as `dm.button` (`stats.follow_up_clicks`).
    ///
    /// An optional `"dm": {"text": "...", "button": {"title": "...", "url":
    /// "https://..."}}`: a link button under the DM, Instagram and Facebook
    /// (`title` 1 to 20 characters, `url` an `https://` address of up to
    /// 900; an `http://` address is a `400 validation_error`, and the
    /// response carries the parsed address, so a space becomes `%20`). With
    /// a button the DM text holds 640 characters (else
    /// 1000). Instagram shows it on every answer (the private reply to a
    /// comment, a DM answer, the link after Follow first or the tap step);
    /// Facebook shows it on a DM answer in Messenger, and a Facebook comment
    /// answer carries the address on its own line under the text instead
    /// (that one is not counted). A tap opens a short link on OmniSocials
    /// that counts it and forwards to `url`; it works for 60 days after the
    /// DM and while the organisation has a plan, and a link checker never
    /// counts. The follow-up's button is counted the same way when its `url`
    /// starts with `https://`. A link written in the DM text itself is
    /// never rewritten or counted. X has no buttons in DMs: a
    /// button there is a `400 dm_button_not_supported` (`null` is fine).
    /// The response carries `actions.dm.button` (`{title, url}` or null,
    /// always null on X) and the stats `linked` (answers sent with a counted
    /// button), `clicked` (those buttons tapped, the first tap per answer),
    /// `follow_up_clicks` and `answered` (people who wrote back within 7
    /// days of the answer). `dm.button` is for `automations().create` and
    /// `update` only: a post's `comment_dm_automation` does not take it
    /// (the server drops it there).
    pub actions: Value,
    /// `json!({"max_sends": 500, "stop_at": "2026-12-31T00:00:00Z"})`, both
    /// optional.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<Value>,
    /// `"active"` (default) or `"paused"` (create as paused).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// Body for `PATCH /automations/:id`
/// (see [`crate::resources::Automations::update`]). Every field is
/// optional; a body with nothing is a `400 no_fields`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateAutomationParams {
    /// The platform cannot change: another platform (or
    /// `instagram_media_id` on a Facebook automation, `facebook_post_id` on
    /// an Instagram one) is a `400 platform_immutable`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    /// New name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Moves the automation to that OmniSocials post.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_id: Option<String>,
    /// Moves an Instagram automation to that Instagram post.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instagram_media_id: Option<String>,
    /// Moves a Facebook automation to that Facebook Page post.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facebook_post_id: Option<String>,
    /// Merged into the stored trigger (see
    /// [`CreateAutomationParams::trigger`]): keys you omit keep their value,
    /// so new `keywords` keep the kinds, the scope and the match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger: Option<Value>,
    /// Merged into the stored actions (see
    /// [`CreateAutomationParams::actions`]): a new `dm.text` keeps the
    /// public reply; `"public_reply": {"enabled": false}` or
    /// `{"variations": []}` turns it off. `follow_gate` merges too:
    /// `{"enabled": false}` keeps its texts, new texts keep the switch,
    /// `null` turns it off. `follow_up` merges the same way: keys left out
    /// keep their value, `tap` merges key by key, `"button": null` removes
    /// the button, and `null`, `false` or `{"enabled": false}` turns it off
    /// and keeps the texts. `dm.button`: left out keeps the stored button,
    /// `null` removes it, a new object replaces it (send `title` and `url`
    /// together); on X it is a `400 dm_button_not_supported`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Value>,
    /// Merged into the stored limits (see
    /// [`CreateAutomationParams::limits`]): `json!({"stop_at": "..."})`
    /// keeps `max_sends`; `json!({"max_sends": null})` removes that limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<Value>,
    /// `"paused"` pauses, `"active"` resumes (an X automation only while X
    /// DMs are on for the workspace, else `409 x_dms_off`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

// ─── Ads ─────────────────────────────────────────────────────────────────────
//
// Ads spend real money once a campaign starts. Boosts and drafts are created
// as drafts (no spend). Starting or raising spend needs a key with the opt-in
// `ads:spend` scope ("Start ads", a second switch under "Ads"; its creator
// needs `manage_ads`): `activate`, `activate_multi`, `resume`,
// `drafts().launch`, a budget raise or any change of a campaign that reached
// the network through `update`, and the parity calls that switch something
// on or raise a budget. Each repeats the amount. Without `ads:spend` these
// calls answer `403 start_in_app` with the page in the app where a person
// does it; on Google (`api_draft_only`) they always do, also with
// `ads:spend`. Pause and delete stay open, except on the networks in
// `api_stop_in_app` (Google). Budgets are in MAJOR currency units (10 = 10
// EUR) in the ad account's currency. Ids are strings, like every other id in
// this crate; the API reads `"42"` and `42` the same.

/// Query for `GET /ads/campaigns`
/// (see [`crate::resources::Ads::list`]). Every field is optional.
#[derive(Debug, Clone, Default)]
pub struct ListAdCampaignsParams {
    /// `"draft"`, `"pending_review"`, `"active"`, `"rejected"`, `"paused"`,
    /// `"completed"` or `"error"`.
    pub status: Option<String>,
    /// `"meta"`, `"pinterest"`, `"tiktok"`, `"linkedin"`, `"x"`, `"google"`,
    /// `"reddit"`, `"snapchat"`, `"openai"` (ads in ChatGPT) or `"microsoft"`.
    pub platform: Option<String>,
    /// `"campaign"` or `"boost"`.
    pub campaign_type: Option<String>,
    /// Campaigns per page, 1 to 100 (default 25).
    pub limit: Option<u32>,
    /// Campaigns to skip.
    pub offset: Option<u32>,
}

/// A campaign budget, in MAJOR currency units (10 = 10 EUR). Network
/// minimums apply (for example TikTok 20 a day).
#[derive(Debug, Clone, Default, Serialize)]
pub struct AdBudget {
    /// `"daily"` (default) or `"lifetime"` (the whole schedule). A draft
    /// budget is always daily: leave it `None` there.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// The amount in major units.
    pub amount: f64,
    /// 3-letter ISO code; must match the ad account's currency.
    pub currency: String,
}

/// When a campaign runs (ISO 8601 datetimes).
#[derive(Debug, Clone, Default, Serialize)]
pub struct AdSchedule {
    /// Start time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_at: Option<String>,
    /// End time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_at: Option<String>,
}

/// Body for `POST /ads/boost` (see [`crate::resources::Ads::boost`]).
#[derive(Debug, Clone, Default, Serialize)]
pub struct BoostPostParams {
    /// OmniSocials id of a published post.
    pub post_id: String,
    /// OmniSocials ad account id (from `list_accounts`, picked in the
    /// dashboard).
    pub ad_account_id: String,
    /// The budget; its currency must match the ad account's.
    pub budget: AdBudget,
    /// `"engagement"`, `"traffic"`, `"awareness"` or `"video_views"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objective: Option<String>,
    /// Unified targeting, e.g. `json!({"countries": ["NL"]})`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targeting: Option<Value>,
    /// When the boost runs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<AdSchedule>,
    /// Network-specific creative fields. TikTok (Spark Ads) needs
    /// `spark_auth_code` (the post owner makes it in the TikTok app: video,
    /// "...", Ad settings, Ad authorization); Google needs `headlines`,
    /// `descriptions` and `logo_url`; TikTok traffic boosts need `link`.
    /// Meta, Pinterest, X and LinkedIn boosts need none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creative: Option<Value>,
    /// Campaign name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Body for `POST /ads/boost-multi` (see
/// [`crate::resources::Ads::boost_multi`]): one draft boost per ad account,
/// each with the SAME budget.
#[derive(Debug, Clone, Default, Serialize)]
pub struct BoostPostMultiParams {
    /// OmniSocials id of a published post.
    pub post_id: String,
    /// Up to 10 ad accounts.
    pub ad_account_ids: Vec<String>,
    /// The budget of each boost.
    pub budget: AdBudget,
    /// See [`BoostPostParams::objective`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objective: Option<String>,
    /// See [`BoostPostParams::targeting`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targeting: Option<Value>,
    /// See [`BoostPostParams::schedule`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<AdSchedule>,
    /// See [`BoostPostParams::creative`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creative: Option<Value>,
    /// Campaign name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Body for `PATCH /ads/campaigns/:id` (see
/// [`crate::resources::Ads::update`]). Every field is optional. A draft
/// changes with `ads:write`. A campaign that reached the network changes
/// only with a key that has `ads:spend` (never on Google); without it the
/// call answers `403 start_in_app`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateAdCampaignParams {
    /// New name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A new goal, only on a draft: `"traffic"`, `"engagement"`,
    /// `"awareness"`, `"video_views"`, or through the API only
    /// `"lead_generation"`, `"conversions"`, `"messages"` or `"calls"`
    /// (`capabilities` says per network what each `needs`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objective: Option<String>,
    /// New budget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget: Option<AdBudget>,
    /// Required to RAISE the budget of a running campaign (a key with
    /// `ads:spend`, outside `api_draft_only`): the new amount again, after
    /// the person agreed to it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm_budget_amount: Option<f64>,
    /// New targeting: unified targeting (`countries`, ages, genders) plus
    /// `network`, the network's own targeting (it may change after the start
    /// too): `json!({"countries": ["NL"], "network": {"include":
    /// {"interest": [{"id": "6003", "name": "Yoga"}]}, "exclude": {},
    /// "audiences": {"include": [], "exclude": []}}})`, ids from
    /// `ads().targeting().search`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targeting: Option<Value>,
    /// New schedule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<AdSchedule>,
    /// New settings, only on a campaign that never started (after the start
    /// `400 settings_locked`: make a copy with
    /// [`crate::resources::Ads::duplicate`]): `optimization` (`conversion`,
    /// `bidding`, `attribution`), `messaging`, `calls`, `lead_form_id`,
    /// `google` (`kind`, `search`, `performance_max`), `microsoft` (`kind`
    /// `"audience"` or `"search"`, and for search `search` with `keywords`,
    /// `negative_keywords` and `search_partners`) and `meta`
    /// (`budget_level`). `capabilities` lists the keys per network.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<Value>,
}

/// Body for `POST /ads/campaigns/:id/second-chance` (see
/// [`crate::resources::Ads::second_chance`]): copy ads of a campaign that ran
/// into a new draft with one ad set. `None` fields are left out.
#[derive(Debug, Clone, Default, Serialize)]
pub struct AdSecondChanceParams {
    /// The ads to copy (the ads of `ads().campaign_ads().list`, or
    /// `second_chance_hint.ad_ids` of [`crate::resources::Ads::get`]), as
    /// numeric strings. Text A and text B of one ad go together. At most 6
    /// ads.
    pub ad_ids: Vec<String>,
    /// The new ad set's amount a day in MAJOR units of the account's currency
    /// (10.0 = 10 EUR). The network minimum applies.
    pub daily_amount: f64,
    /// When the copies start (ISO 8601). `None` = as soon as the draft starts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_at: Option<String>,
    /// How many days the copies run. `None` = the source campaign's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_days: Option<u32>,
    /// Meta only: each copy shows the original's post, so its likes and
    /// comments stay. `None` = false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_engagement: Option<bool>,
}

/// Body for `POST /ads/research/keywords` (see
/// [`crate::resources::Ads::research_keywords`]). Give `keywords`, `url` or
/// both.
#[derive(Debug, Clone, Default, Serialize)]
pub struct KeywordResearchParams {
    /// Seed keywords, up to 20.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords: Option<Vec<String>>,
    /// A landing page or homepage to take ideas from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// ISO 3166-1 alpha-2, default `"US"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// ISO 639-1, default `"en"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// 1 to 500, default 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Only needed when the workspace has more than one Google Ads account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ad_account_id: Option<String>,
}

/// Body for `POST /ads/research/keywords/metrics` (see
/// [`crate::resources::Ads::keyword_metrics`]).
#[derive(Debug, Clone, Default, Serialize)]
pub struct KeywordMetricsParams {
    /// The exact keywords to measure.
    pub keywords: Vec<String>,
    /// ISO 3166-1 alpha-2, default `"US"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// ISO 639-1, default `"en"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Only needed when the workspace has more than one Google Ads account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ad_account_id: Option<String>,
}

/// One network of [`AdDraftParams::platforms`]: a network key, or a key with
/// its own daily amount or ad account.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum AdDraftPlatform {
    /// A network key: `"meta"`, `"pinterest"`, `"tiktok"`, `"linkedin"`,
    /// `"x"`, `"google"`, `"reddit"`, `"snapchat"`, `"openai"` (ads in ChatGPT) or `"microsoft"`.
    Key(String),
    /// A network with its own daily amount or ad account.
    Detailed {
        /// The network key.
        platform: String,
        /// The daily amount on this network, in major units.
        #[serde(skip_serializing_if = "Option::is_none")]
        budget_amount: Option<f64>,
        /// The ad account on this network.
        #[serde(skip_serializing_if = "Option::is_none")]
        ad_account_id: Option<String>,
        /// The settings of this network (see
        /// [`UpdateAdCampaignParams::settings`]); `None` keeps the stored
        /// settings on an update.
        #[serde(skip_serializing_if = "Option::is_none")]
        settings: Option<Value>,
    },
}

impl From<&str> for AdDraftPlatform {
    fn from(value: &str) -> Self {
        AdDraftPlatform::Key(value.to_owned())
    }
}

impl From<String> for AdDraftPlatform {
    fn from(value: String) -> Self {
        AdDraftPlatform::Key(value)
    }
}

/// How long a draft runs, and when it starts.
#[derive(Debug, Clone, Default, Serialize)]
pub struct AdDraftSchedule {
    /// Days; `None` is sent as `null` and runs the ad until it is stopped.
    pub duration_days: Option<u32>,
    /// When the ads start. `Some(Some(..))` sets a date and time WITH its
    /// offset (ISO 8601, for example `"2026-12-10T07:00:00-05:00"`, at most
    /// 90 days ahead; a date without a time or without an offset answers
    /// `400 validation_error`). `Some(None)` sends JSON `null` and removes the
    /// planned start. `None` leaves the key out and keeps the draft's planned
    /// start (on create: no planned start). The draft still starts only when a
    /// person presses Start in OmniSocials; from then on the networks wait for
    /// this time, and a time that has passed by then starts at once. Google
    /// and Microsoft start on that day in the ad account's time zone (no time
    /// of day). The draft answers `schedule.start_at` as the planned start in
    /// UTC, `null` when it starts as soon as the person starts it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_at: Option<Option<String>>,
}

/// Who a draft reaches.
#[derive(Debug, Clone, Default, Serialize)]
pub struct AdDraftTargeting {
    /// ISO country codes.
    pub countries: Vec<String>,
    /// `true` (the default) lets the network find the audience (no age or
    /// gender limits).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automatic_audience: Option<bool>,
    /// Lowest age.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub age_min: Option<u32>,
    /// Highest age.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub age_max: Option<u32>,
    /// `"male"`, `"female"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub genders: Option<Vec<String>>,
    /// `"automatic"` (default) or `"feeds"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placements: Option<String>,
    /// LinkedIn's EU statement: `"NOT_POLITICAL"` or `"POLITICAL"`.
    /// Microsoft takes no political ads: `"POLITICAL"` answers
    /// `microsoft_political_ads_not_allowed` there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub political_intent: Option<String>,
    /// Meta's special ad categories (housing, employment, financial
    /// products, ...).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub special_ad_categories: Option<Vec<String>>,
    /// The countries of the special ad categories.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub special_ad_category_country: Option<Vec<String>>,
    /// Meta's verified payer per regional category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regional_identities: Option<Value>,
    /// The network's own targeting per network key, e.g. `json!({"meta":
    /// {"include": {"interest": [{"id": "6003", "name": "Yoga"}]},
    /// "audiences": {"exclude": [{"id": "aud-1"}]}}})`, ids from
    /// `ads().targeting().search`. `location` entries replace `countries` on
    /// that network. `None` keeps each network's stored targeting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub networks: Option<Value>,
}

/// One picture or video of a draft ad.
#[derive(Debug, Clone, Default, Serialize)]
pub struct AdMediaFile {
    /// Public URL.
    pub url: String,
    /// `"image"` or `"video"`.
    #[serde(rename = "type")]
    pub r#type: String,
    /// Width in pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Height in pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// Seconds, for a video.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    /// Cover picture of a video.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
}

/// Extra files for one kind of placement.
#[derive(Debug, Clone, Default, Serialize)]
pub struct AdPlacementMedia {
    /// Meta only, optional: a second picture or video for Stories and
    /// Reels, upright 9:16 (1080 x 1920), the same kind as the main file.
    /// Without it Meta fits the main file. Not for the engagement goal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stories_reels: Option<AdMediaFile>,
}

/// One ad of a draft: written once, mapped onto every network.
#[derive(Debug, Clone, Default, Serialize)]
pub struct AdDraftAd {
    /// Your own key for the ad.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Ad name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The pictures or videos.
    pub media: Vec<AdMediaFile>,
    /// The main text.
    pub primary_text: String,
    /// A second text: the network tests A against B (a second ad).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_text_b: Option<String>,
    /// Headline.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headline: Option<String>,
    /// Description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A button key from `capabilities` `ctas`, e.g. `"shop_now"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cta: Option<String>,
    /// The website the ad opens.
    pub link: String,
    /// Per network text that replaces the shared text, e.g.
    /// `json!({"x": {"primary_text": "..."}})`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overrides: Option<Value>,
    /// Network-only fields, e.g. `json!({"google": {"business_name": "...",
    /// "logo": {"url": "..."}}})`. Meta: `lead_form_id`, `primary_texts`,
    /// `headlines`, `creative_features`, `media_ref`, `partnership`; TikTok:
    /// `spark_auth_code`, `lead_form_id`, `media_ref`; LinkedIn and
    /// Pinterest: `lead_form_id`; X: `media_ref`; Google: `business_name`,
    /// `logo`, `responsive_search_ad`; Microsoft: `business_name` (required
    /// on Audience ads), `long_headline`, `logo` (square, 128 px or more),
    /// `responsive_search_ad` (a Search campaign); OpenAI (ChatGPT):
    /// `context_hints` (`capabilities` lists them as `ad_fields`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<Value>,
    /// Extra files per placement (Meta Stories and Reels).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placement_media: Option<AdPlacementMedia>,
}

/// One ad set of a draft ([`AdDraftParams::ad_sets`]). It becomes its own
/// campaign on every network of the draft, with its own daily amount and
/// ads. Targeting, schedule, goal and networks come from the draft. The
/// draft answers each set in `ad_sets` (`key`, `name`, `position`,
/// `budget_amount`, `budget_amounts`, `ads`, `campaign_ids`).
#[derive(Debug, Clone, Default, Serialize)]
pub struct AdDraftAdSet {
    /// The key the draft answered in `ad_sets[].key`. Pass it on `update`
    /// to keep this ad set and its campaigns. `None` or an unknown key makes
    /// a new ad set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// At most 80 characters. With 2 or more ad sets each network campaign
    /// is named "<draft name> · <set name>". `None`: "Ad set 1", "Ad set 2"
    /// and so on; a name used twice gets its number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// This ad set's daily amount per network, in major units (10 = 10 a
    /// day). `None`: the draft's `budget.amount`. The amounts of all ad sets
    /// add up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget_amount: Option<f64>,
    /// This ad set's own daily amount on one network, keyed by network (for
    /// example `"tiktok"` to `20.0`). It wins over `budget_amount` there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget_amounts: Option<HashMap<String, f64>>,
    /// 1 to 6 ads, the same shape as [`AdDraftParams::ads`].
    pub ads: Vec<AdDraftAd>,
}

/// Body for `POST /ads/drafts` and `PUT /ads/drafts/:group_id` (the full
/// draft; see [`crate::resources::AdDrafts::create`]).
#[derive(Debug, Clone, Default, Serialize)]
pub struct AdDraftParams {
    /// Draft name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `"traffic"`, `"engagement"`, `"awareness"` or `"video_views"`, or
    /// through the API only `"lead_generation"`, `"conversions"`,
    /// `"messages"` or `"calls"` (`capabilities` says per network what each
    /// `needs`: a lead form, a conversion, messaging or a phone number in
    /// the network's `settings`).
    pub objective: String,
    /// The networks: `vec!["meta".into(), "linkedin".into()]`, or
    /// [`AdDraftPlatform::Detailed`] entries for a daily amount or an ad
    /// account per network.
    pub platforms: Vec<AdDraftPlatform>,
    /// The daily amount per network (leave `type` `None`).
    pub budget: AdBudget,
    /// How long it runs; `None` leaves it out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<AdDraftSchedule>,
    /// Who it reaches.
    pub targeting: AdDraftTargeting,
    /// The ads of a draft with one ad set (1 to 6). An empty list is left
    /// out: leave it empty when you send `ad_sets`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ads: Vec<AdDraftAd>,
    /// 1 to 20 ad sets (2026-12-10). Each becomes its own campaign on every
    /// network, with its own name, daily amount and 1 to 6 ads; targeting,
    /// schedule, goal and networks are shared. Send `ads` or `ad_sets`, not
    /// both: ads in both answer `400 validation_error`. On `update` send
    /// every ad set again, each with the `key` the draft answered: a set
    /// without a known key is new, and a set you leave out loses its
    /// campaigns that never started. A draft with 2 or more ad sets refuses
    /// the flat `ads` (`400 validation_error`, `param: "ad_sets"`). `None`
    /// leaves the key out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ad_sets: Option<Vec<AdDraftAdSet>>,
    /// Tracking tags on every new ad: `utm_source` (the network),
    /// `utm_medium=paid`, `utm_campaign` (the OmniSocials campaign id) and
    /// `utm_content` (the OmniSocials ad id), added to the ad's link at the
    /// start, so the results your site records can be uploaded per ad
    /// (`ads().results().upload` with `utm_content`). Your own `utm_*` on the
    /// link win, key by key. Never on boosts or on ads that already run; a
    /// link that would pass the network's length limit stays untagged.
    /// `None` leaves the key out and keeps the draft's choice (a new draft:
    /// on); `Some(false)` switches them off. The draft answers
    /// `tracking_tags`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking_tags: Option<bool>,
    /// [`crate::resources::AdDrafts::create`] only (`update` never sends
    /// it): the `batch_id` an earlier draft of this task answered, so this
    /// draft joins its review, one page where the person checks and starts
    /// every draft of the task. `None` on the first draft: it starts a new
    /// review, and the answer carries `batch_id` and `batch_review_url`. Not
    /// a uuid answers `400 validation_error`, not a review of this workspace
    /// `404 batch_not_found`, a review with 50 drafts `409 batch_full`; a
    /// refused `batch_id` makes no draft.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub batch_id: Option<String>,
}

/// Body for `POST /ads/drafts/:group_id/account` (see
/// [`crate::resources::AdDrafts::attach_account`]).
#[derive(Debug, Clone, Default, Serialize)]
pub struct AttachAdDraftAccountParams {
    /// The network key.
    pub platform: String,
    /// OmniSocials ad account id of the same network.
    pub ad_account_id: String,
}

/// Body for `POST /ads/drafts/:group_id/launch` (see
/// [`crate::resources::AdDrafts::launch`]). Give `confirm_budget_amount`
/// (one daily amount for every network) or `confirm_budget_amounts` (per
/// campaign id). Each must equal that campaign's daily amount, else
/// `400 budget_confirmation_required` and nothing is written. Needs a key
/// with `ads:spend`: without it the call answers `403 start_in_app` with the
/// draft's page. A network in `api_draft_only` (Google) is skipped with code
/// `start_in_app`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct LaunchAdDraftParams {
    /// The daily amount of every network, as the person confirmed it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm_budget_amount: Option<f64>,
    /// The daily amount per campaign id, as the person confirmed it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm_budget_amounts: Option<HashMap<String, f64>>,
}

/// Body for `POST /ads/creatives` (see
/// [`crate::resources::AdCreatives::make`]). A make costs 1 credit per
/// version (3 per make).
#[derive(Debug, Clone, Default, Serialize)]
pub struct MakeAdCreativesParams {
    /// The ad type, a key of `makes` in `GET /ads/creatives/types` (for
    /// example `"testimonial"`).
    pub ad_type: String,
    /// What the ad should say, at most 1,500 characters. Start from
    /// `briefs[ad_type]`; for the fact types fill in its lines. Facts are
    /// never made up: a missing one shows as a `[placeholder]`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brief: Option<String>,
    /// The example the make follows (an `items[].id` of the same type);
    /// `None` = the type's own example.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub example_id: Option<String>,
}

/// Query for `GET /ads/creatives` (see
/// [`crate::resources::AdCreatives::list`]). Every field is optional.
#[derive(Debug, Clone, Default)]
pub struct ListAdCreativesParams {
    /// The 3 versions of one make (the `batch_id` of the make).
    pub batch_id: Option<String>,
    /// Versions per page, 1 to 60 (default 30).
    pub limit: Option<u32>,
    /// A `created_at`: the next page (the answer's `next_before`).
    pub before: Option<String>,
}

// ─── Inbox ───────────────────────────────────────────────────────────────────

/// Query for `GET /inbox/conversations`.
///
/// The endpoint is cursor-paginated: read `pagination.next_cursor` from the
/// response and pass it back as [`cursor`](ListConversationsParams::cursor) to
/// fetch the next page (stop when `pagination.has_more` is `false`).
#[derive(Debug, Clone, Default)]
pub struct ListConversationsParams {
    /// Restrict to one platform: `"instagram"`, `"facebook"`, `"linkedin"`,
    /// `"tiktok"`, `"youtube"`, `"x"`, or `"threads"`.
    pub platform: Option<String>,
    /// Conversation type: `"dm"`, `"comment"`, or `"mention"`. Threads has
    /// `"comment"` and `"mention"` only (no DMs).
    pub r#type: Option<String>,
    /// When `true`, only return conversations that have unread messages.
    pub unread: Option<bool>,
    /// When `true`, only return conversations that still need an answer: the
    /// customer's latest DM has no reply after it (Instagram/Facebook DMs
    /// past Meta's 24-hour messaging window included: they cannot be
    /// answered through the API, but the customer is still waiting), or a
    /// comment/mention that has not been replied to and is not hidden.
    /// Replies typed in the native apps count as answers (they are mirrored
    /// into the inbox). Read state is ignored here; use
    /// [`next`](crate::resources::Inbox::next) for a work queue.
    pub unanswered: Option<bool>,
    /// Max conversations to return (1-100).
    pub limit: Option<u32>,
    /// Opaque cursor from a previous page's `pagination.next_cursor`.
    pub cursor: Option<String>,
}

/// Query for `GET /inbox/conversations/:id/messages`.
///
/// Cursor-paginated with the same `next_cursor` / `has_more` / `limit`
/// pagination shape as [`ListConversationsParams`].
#[derive(Debug, Clone, Default)]
pub struct GetMessagesParams {
    /// Max messages to return.
    pub limit: Option<u32>,
    /// Opaque cursor from a previous page's `pagination.next_cursor`.
    pub cursor: Option<String>,
}

/// Body for `POST /inbox/conversations/:id/reply`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ReplyParams {
    /// The reply text. Optional when `attachment_url` is set — an
    /// attachment-only reply is allowed.
    pub text: String,
    /// Public URL of a single attachment to send with the reply (Facebook
    /// and Instagram DMs only; other platforms are text-only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachment_url: Option<String>,
    /// Attachment kind: `"image"`, `"video"`, `"audio"`, or `"file"`. Pair
    /// with `attachment_url`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachment_type: Option<String>,
    /// For comment and mention threads: the inbox id of the specific incoming
    /// comment being answered (`message.id` from
    /// [`next`](crate::resources::Inbox::next), or a message `id` from
    /// [`get_messages`](crate::resources::Inbox::get_messages)). Every
    /// comment on a post shares one conversation, so without it the reply is
    /// posted under the newest comment on the post, which may be a different
    /// person than the one you drafted for. Always set it when replying to
    /// an item served by the queue. Ignored for DMs (a DM reply goes to the
    /// conversation). 404 `not_found` when it is not an incoming message of
    /// this conversation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<String>,
    /// When `true`, the response also carries `next` (the next conversation
    /// that needs an answer, the same object
    /// [`next`](crate::resources::Inbox::next) returns under `data`, using
    /// its default queue order and filters; `null` when nothing is waiting)
    /// and `remaining`. Saves the extra call when working through the inbox.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_next: Option<bool>,
    /// Facebook comment replies only: when `true`, OmniSocials puts the tag
    /// `@[<commenter id>]` before `text`, so the reply starts with the
    /// commenter's name as a clickable link and Facebook notifies them. Do
    /// not write the name or `@[id]` in `text` yourself. Only on comments on
    /// the Facebook Page's own posts; any other conversation (other
    /// platforms, Facebook DMs and mention conversations, a comment with no
    /// Facebook user id) fails with status 400 and code
    /// `mention_not_supported`, and nothing is sent. The response then
    /// carries `mention`: `{ "status", "name", "message" }`, where `status`
    /// is `"tagged"`, `"plain_name"`, `"failed"` or `"unverified"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mention_author: Option<bool>,
}

/// Query for `GET /inbox/next`. All fields are optional.
#[derive(Debug, Clone, Default)]
pub struct NextUnansweredParams {
    /// Only items from one platform: `"instagram"`, `"facebook"`,
    /// `"linkedin"`, `"tiktok"`, `"youtube"`, `"x"`, or `"threads"`.
    pub platform: Option<String>,
    /// Only items of one type: `"dm"`, `"comment"`, or `"mention"`.
    pub r#type: Option<String>,
    /// `"oldest"` (the default: the item that has waited longest first) or
    /// `"newest"` (the most recent).
    pub order: Option<String>,
    /// Also serve items that were marked read but never answered. By default
    /// only unread items are served, so marking a conversation read is the
    /// durable way to skip it.
    pub include_read: Option<bool>,
    /// Conversation ids to leave out of this call (a session-local skip; up
    /// to 100). Sent comma-separated.
    pub exclude: Option<Vec<String>>,
}

// ─── Webhooks ────────────────────────────────────────────────────────────────

/// Body for `POST /webhooks`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateWebhookParams {
    /// HTTPS endpoint that will receive event deliveries.
    pub url: String,
    /// Events to subscribe to: `post.scheduled`, `post.published`,
    /// `post.failed`, `post.approved`, `post.rejected`, `ad.status_changed`
    /// (its `data` is the campaign, not a post), `ad.created`, `ad.updated`,
    /// `ad.review`, `ad.delivery_issue`, `campaign.created`,
    /// `campaign.updated`, `campaign.budget`, `lead.received`,
    /// `ads.sync_failed`, `ads.sync_recovered`,
    /// `ads.initial_sync_completed`, `ad_rule.triggered`, and
    /// `x_statistics.paused` / `x_statistics.resumed`
    /// ([`crate::X_STATISTICS_WEBHOOK_EVENTS`]). Any ads event needs
    /// the `ads:read` scope on the key and `access_ads` for its person, else
    /// `403 insufficient_scope` / `insufficient_permission`.
    pub events: Vec<String>,
}

/// Body for `PATCH /webhooks/:id`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateWebhookParams {
    /// New HTTPS endpoint URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// New event subscription list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
    /// Pause (`false`) or resume (`true`) deliveries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}
