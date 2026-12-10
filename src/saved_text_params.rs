//! Typed request parameters (and an optional typed answer) for saved texts
//! (`/saved-texts`).
//!
//! A saved text is a first comment or a DM the workspace saved once under a
//! name, to pick again next to the field in the app (the Saved menu). A pick
//! copies the text: pass `text` as a channel's `first_comment` on
//! `posts().create(...)`, or as an automation's `actions.dm.text` (and
//! `button` as `actions.dm.button`).

use serde::{Deserialize, Serialize};

/// The link button under a saved DM: `title` 1 to 20 characters, `url`
/// starting with `https://` (at most 900 characters). The URL is stored as
/// the parsed address (`https://example.com` becomes `https://example.com/`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedTextButton {
    /// 1 to 20 characters.
    pub title: String,
    /// Starts with `https://`.
    pub url: String,
}

/// A saved text as the API returns it. The resource methods return
/// [`serde_json::Value`]; this struct is an optional typed target:
/// `serde_json::from_value::<SavedText>(answer["data"].clone())`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedText {
    /// The saved text's id.
    pub id: String,
    /// `"first_comment"` or `"dm"`. Never changes.
    pub kind: String,
    /// Unique per kind in the workspace (case-insensitive), at most 120
    /// characters.
    pub name: String,
    /// The text, line breaks kept.
    pub text: String,
    /// The DM's link button, `None` when there is none (always `None` on a
    /// first comment).
    pub button: Option<SavedTextButton>,
    /// ISO 8601.
    #[serde(default)]
    pub created_at: Option<String>,
    /// ISO 8601.
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// Query for `GET /saved-texts`. Every field is optional.
#[derive(Debug, Clone, Default)]
pub struct ListSavedTextsParams {
    /// `"first_comment"` or `"dm"`: only that kind. `None` lists both kinds,
    /// ordered by kind, then name.
    pub kind: Option<String>,
}

/// Body for `POST /saved-texts`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateSavedTextParams {
    /// `"first_comment"` or `"dm"`.
    pub kind: String,
    /// At most 120 characters, unique per kind in the workspace
    /// (case-insensitive).
    pub name: String,
    /// A first comment holds 1 to 2,200 characters, a DM 1 to 1,000 (640
    /// with a `button`). A longer text is refused, never cut.
    pub text: String,
    /// A link button under a DM (`"dm"` only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button: Option<SavedTextButton>,
}

/// Body for `PATCH /saved-texts/:id`. A field left `None` keeps its value.
/// The kind never changes.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateSavedTextParams {
    /// New name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New text (the limits of the saved text's kind).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// `Some(Some(button))` replaces the stored button, `Some(None)` sends
    /// JSON `null` (removes it), `None` leaves it untouched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button: Option<Option<SavedTextButton>>,
}
