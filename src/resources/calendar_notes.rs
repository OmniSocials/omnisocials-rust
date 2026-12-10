use serde_json::Value;

use crate::client::{encode_path_segment, Client};
use crate::error::Error;
use crate::types::{CreateCalendarNoteParams, ListCalendarNotesParams, UpdateCalendarNoteParams};

/// `client.calendar_notes()`: notes on a calendar day, and manual posts. A
/// manual post (`kind: "manual_post"`) is a placeholder for a post the team
/// makes by hand in a network's own app, for a format or a network
/// OmniSocials does not publish (a Story with a poll, a WhatsApp status).
/// OmniSocials never publishes it: with a time the maker gets a notice in the
/// app's bell, and someone marks it as posted with [`Self::update`] and
/// `posted: Some(true)`. Reads need the `posts:read` scope, writes
/// `posts:write`.
#[derive(Debug, Clone, Copy)]
pub struct CalendarNotes<'a> {
    pub(crate) client: &'a Client,
}

impl CalendarNotes<'_> {
    /// `GET /calendar/notes` - the notes and manual posts of the key's
    /// workspace, by day, from `start_date` to `end_date` (default today and
    /// the next 30 days, at most 366 days). Answers `{ data, start_date,
    /// end_date, timezone }`.
    pub async fn list(&self, params: ListCalendarNotesParams) -> Result<Value, Error> {
        let mut query = Vec::new();
        if let Some(start_date) = params.start_date {
            query.push(("start_date", start_date));
        }
        if let Some(end_date) = params.end_date {
            query.push(("end_date", end_date));
        }
        if let Some(kind) = params.kind {
            query.push(("kind", kind));
        }
        if let Some(state) = params.state {
            query.push(("state", state));
        }
        if let Some(timezone) = params.timezone {
            query.push(("timezone", timezone));
        }
        self.client.get("/calendar/notes", query).await
    }

    /// `GET /calendar/notes/:id` - one note or manual post of the key's
    /// workspace (404 `not_found` for one of another workspace). `timezone`
    /// is the IANA time zone of its `time` and `state` (default: the
    /// person's OmniSocials setting, else UTC).
    pub async fn get(&self, id: &str, timezone: Option<&str>) -> Result<Value, Error> {
        let mut query = Vec::new();
        if let Some(timezone) = timezone {
            query.push(("timezone", timezone.to_owned()));
        }
        self.client
            .get(&format!("/calendar/notes/{}", encode_path_segment(id)), query)
            .await
    }

    /// `POST /calendar/notes` - add a note, or a manual post (`kind:
    /// "manual_post"`, with 1 to 6 `channels`). With a `time` the maker gets
    /// a notice in the app's bell at that time (turn it off with `remind:
    /// Some(false)`). Answers 201 `{ data, timezone }`.
    pub async fn create(&self, params: CreateCalendarNoteParams) -> Result<Value, Error> {
        self.client.post_json("/calendar/notes", &params).await
    }

    /// `PATCH /calendar/notes/:id` - change a note or a manual post, move it
    /// to another `date`, or mark a manual post as posted (`posted:
    /// Some(true)`, with an optional `posted_url`) or back (`Some(false)`).
    /// Anyone who may create posts changes a manual post; a plain note only
    /// its maker (403 `forbidden`).
    pub async fn update(&self, id: &str, params: UpdateCalendarNoteParams) -> Result<Value, Error> {
        self.client
            .patch_json(&format!("/calendar/notes/{}", encode_path_segment(id)), &params)
            .await
    }

    /// `DELETE /calendar/notes/:id` - delete a note or a manual post (a
    /// queued bell does not ring). Answers `{ data: { id, deleted: true } }`.
    /// Anyone who may create posts deletes a manual post; a plain note only
    /// its maker (403 `forbidden`).
    pub async fn delete(&self, id: &str) -> Result<Value, Error> {
        self.client
            .delete(&format!("/calendar/notes/{}", encode_path_segment(id)))
            .await
    }
}
