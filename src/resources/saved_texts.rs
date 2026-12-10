use serde_json::Value;

use crate::client::{encode_path_segment, Client};
use crate::error::Error;
use crate::saved_text_params::{CreateSavedTextParams, ListSavedTextsParams, UpdateSavedTextParams};

/// `client.saved_texts()`: a first comment or a DM the workspace saved once
/// under a name, to pick again next to the field in the app (the Saved
/// menu). A pick copies the text, nothing points at the saved text. Uses the
/// `posts:read` / `posts:write` scopes; reading also needs a role that may
/// create and schedule posts or use the social inbox (403
/// `insufficient_permission`). Errors carry `invalid_kind`, `name_required`,
/// `text_required`, `text_too_long`, `invalid_button`, `duplicate_name`,
/// `no_fields`, `kind_cannot_change` (400), `not_found` (404) and
/// `saved_text_limit` (409, 200 per kind per workspace). Read an answer as
/// [`crate::SavedText`] with `serde_json::from_value`.
#[derive(Debug, Clone, Copy)]
pub struct SavedTexts<'a> {
    pub(crate) client: &'a Client,
}

impl SavedTexts<'_> {
    /// `GET /saved-texts` - the workspace's saved texts, optionally only one
    /// `kind` (`"first_comment"` or `"dm"`).
    pub async fn list(&self, params: ListSavedTextsParams) -> Result<Value, Error> {
        let mut query = Vec::new();
        if let Some(kind) = params.kind {
            query.push(("kind", kind));
        }
        self.client.get("/saved-texts", query).await
    }

    /// `GET /saved-texts/:id` - one saved text.
    pub async fn get(&self, id: &str) -> Result<Value, Error> {
        self.client
            .get(&format!("/saved-texts/{}", encode_path_segment(id)), Vec::new())
            .await
    }

    /// `POST /saved-texts` - save a text (201). The name is unique per kind
    /// in the workspace (case-insensitive).
    pub async fn create(&self, params: CreateSavedTextParams) -> Result<Value, Error> {
        self.client.post_json("/saved-texts", &params).await
    }

    /// `PATCH /saved-texts/:id` - change the name, the text or the button
    /// (`button: Some(None)` removes it).
    pub async fn update(&self, id: &str, params: UpdateSavedTextParams) -> Result<Value, Error> {
        self.client
            .patch_json(&format!("/saved-texts/{}", encode_path_segment(id)), &params)
            .await
    }

    /// `DELETE /saved-texts/:id` - delete a saved text. Resolves to
    /// [`Value::Null`] (204).
    pub async fn delete(&self, id: &str) -> Result<Value, Error> {
        self.client
            .delete(&format!("/saved-texts/{}", encode_path_segment(id)))
            .await
    }
}
