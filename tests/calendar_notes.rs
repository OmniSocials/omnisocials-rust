//! Calendar notes and manual posts: param serialization (unset fields
//! dropped, explicit `null` to clear) and the requests the
//! `calendar_notes()` resource sends, against a tiny std `TcpListener` HTTP
//! stub.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread::JoinHandle;

use omnisocials::{
    Client, CreateCalendarNoteParams, Error, ListCalendarNotesParams, UpdateCalendarNoteParams,
};
use serde_json::{json, Value};

// ─── Params ──────────────────────────────────────────────────────────────────

#[test]
fn create_params_drop_unset_fields() {
    let note = serde_json::to_value(CreateCalendarNoteParams {
        title: "Team offsite".into(),
        date: "2026-12-15".into(),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(note, json!({ "title": "Team offsite", "date": "2026-12-15" }));

    let manual = serde_json::to_value(CreateCalendarNoteParams {
        kind: Some("manual_post".into()),
        title: "Poll: which colour next?".into(),
        date: "2026-12-12".into(),
        time: Some("18:00".into()),
        timezone: Some("Europe/Amsterdam".into()),
        channels: Some(vec!["instagram".into(), "whatsapp".into()]),
        format: Some("Story with a poll".into()),
        remind: Some(false),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        manual,
        json!({
            "kind": "manual_post",
            "title": "Poll: which colour next?",
            "date": "2026-12-12",
            "time": "18:00",
            "timezone": "Europe/Amsterdam",
            "channels": ["instagram", "whatsapp"],
            "format": "Story with a poll",
            "remind": false
        })
    );
}

#[test]
fn update_params_send_null_only_when_asked() {
    let untouched = serde_json::to_value(UpdateCalendarNoteParams::default()).unwrap();
    assert_eq!(untouched, json!({}));

    let day_only = serde_json::to_value(UpdateCalendarNoteParams { time: Some(None), ..Default::default() }).unwrap();
    assert_eq!(day_only, json!({ "time": null }));

    let default_colour = serde_json::to_value(UpdateCalendarNoteParams { color: Some(None), ..Default::default() }).unwrap();
    assert_eq!(default_colour, json!({ "color": null }));

    let cleared = serde_json::to_value(UpdateCalendarNoteParams {
        description: Some(None),
        format: Some(None),
        posted_url: Some(None),
        posted: Some(false),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        cleared,
        json!({ "description": null, "format": null, "posted": false, "posted_url": null })
    );

    let set = serde_json::to_value(UpdateCalendarNoteParams {
        time: Some(Some("09:30".into())),
        description: Some(Some("Use the new logo".into())),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(set, json!({ "time": "09:30", "description": "Use the new logo" }));
}

// ─── Stub server ─────────────────────────────────────────────────────────────

fn http_response(status: u16, reason: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn spawn_stub(responses: Vec<String>) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub listener");
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    let handle = std::thread::spawn(move || {
        let mut captured = Vec::new();
        for response in responses {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut raw = Vec::new();
            let mut buf = [0u8; 16 * 1024];
            loop {
                let n = stream.read(&mut buf).expect("read request");
                if n == 0 {
                    break;
                }
                raw.extend_from_slice(&buf[..n]);
                if let Some(end) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                    let headers = String::from_utf8_lossy(&raw[..end]).to_lowercase();
                    let length = headers
                        .lines()
                        .find_map(|line| line.strip_prefix("content-length:"))
                        .and_then(|value| value.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    if raw.len() >= end + 4 + length {
                        break;
                    }
                }
            }
            captured.push(String::from_utf8_lossy(&raw).to_string());
            stream.write_all(response.as_bytes()).expect("write response");
            stream.flush().ok();
        }
        captured
    });
    (base_url, handle)
}

fn client_for(base_url: &str) -> Client {
    Client::builder()
        .api_key("omsk_test_stub_fake_key")
        .base_url(base_url)
        .max_retries(0)
        .build()
        .expect("build client")
}

fn body_of(request: &str) -> Value {
    let start = request.find("\r\n\r\n").unwrap() + 4;
    serde_json::from_str(&request[start..]).unwrap()
}

const NOTE: &str = r#"{"id":"41","kind":"manual_post","title":"Poll: which colour next?","description":null,"date":"2026-12-12","time":"18:00","due_at":"2026-12-12T17:00:00.000Z","channels":["instagram","whatsapp"],"format":"Story with a poll","remind":true,"reminder_sent_at":null,"state":"due","posted_at":null,"posted_by":null,"posted_url":null,"color":null,"created_by":{"id":"7","name":"Sam"},"created_at":"2026-12-09T10:00:00.000Z","updated_at":"2026-12-09T10:00:00.000Z"}"#;

// ─── Requests ────────────────────────────────────────────────────────────────

#[tokio::test]
async fn calendar_notes_resource_sends_each_call() {
    let (base_url, handle) = spawn_stub(vec![
        http_response(
            200,
            "OK",
            &format!(
                r#"{{"data":[{NOTE}],"start_date":"2026-12-01","end_date":"2026-12-31","timezone":"Europe/Amsterdam"}}"#
            ),
        ),
        http_response(201, "Created", &format!(r#"{{"data":{NOTE},"timezone":"Europe/Amsterdam"}}"#)),
        http_response(200, "OK", &format!(r#"{{"data":{NOTE},"timezone":"America/New_York"}}"#)),
        http_response(200, "OK", &format!(r#"{{"data":{NOTE},"timezone":"UTC"}}"#)),
        http_response(200, "OK", &format!(r#"{{"data":{NOTE},"timezone":"UTC"}}"#)),
        http_response(200, "OK", &format!(r#"{{"data":{NOTE},"timezone":"UTC"}}"#)),
        http_response(200, "OK", r#"{"data":{"id":"n 1/x","deleted":true}}"#),
    ]);
    let client = client_for(&base_url);
    let notes = client.calendar_notes();

    let list = notes
        .list(ListCalendarNotesParams {
            start_date: Some("2026-12-01".into()),
            end_date: Some("2026-12-31".into()),
            state: Some("due".into()),
            timezone: Some("Europe/Amsterdam".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    let created = notes
        .create(CreateCalendarNoteParams {
            kind: Some("manual_post".into()),
            title: "Poll: which colour next?".into(),
            date: "2026-12-12".into(),
            time: Some("18:00".into()),
            channels: Some(vec!["instagram".into(), "whatsapp".into()]),
            ..Default::default()
        })
        .await
        .unwrap();
    let got = notes.get("n 1/x", Some("America/New_York")).await.unwrap();
    notes.get("41", None).await.unwrap();
    notes
        .update("n 1/x", UpdateCalendarNoteParams { time: Some(None), ..Default::default() })
        .await
        .unwrap();
    notes
        .update(
            "41",
            UpdateCalendarNoteParams {
                posted: Some(true),
                posted_url: Some(Some("https://www.instagram.com/stories/omnisocials/1234567890".into())),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let deleted = notes.delete("n 1/x").await.unwrap();

    assert_eq!(list["timezone"], "Europe/Amsterdam");
    assert_eq!(list["start_date"], "2026-12-01");
    assert_eq!(list["data"][0]["state"], "due");
    assert_eq!(list["data"][0]["created_by"]["name"], "Sam");
    assert_eq!(created["data"]["id"], "41");
    assert_eq!(got["timezone"], "America/New_York");
    assert_eq!(deleted, json!({ "data": { "id": "n 1/x", "deleted": true } }));

    let captured = handle.join().unwrap();
    assert!(
        captured[0].starts_with(
            "GET /calendar/notes?start_date=2026-12-01&end_date=2026-12-31&state=due&timezone=Europe%2FAmsterdam HTTP/1.1"
        ),
        "{}",
        captured[0]
    );
    assert!(captured[1].starts_with("POST /calendar/notes HTTP/1.1"), "{}", captured[1]);
    assert_eq!(
        body_of(&captured[1]),
        json!({
            "kind": "manual_post",
            "title": "Poll: which colour next?",
            "date": "2026-12-12",
            "time": "18:00",
            "channels": ["instagram", "whatsapp"]
        })
    );
    assert!(
        captured[2].starts_with("GET /calendar/notes/n%201%2Fx?timezone=America%2FNew_York HTTP/1.1"),
        "{}",
        captured[2]
    );
    assert!(captured[3].starts_with("GET /calendar/notes/41 HTTP/1.1"), "{}", captured[3]);
    assert!(captured[4].starts_with("PATCH /calendar/notes/n%201%2Fx HTTP/1.1"), "{}", captured[4]);
    assert_eq!(body_of(&captured[4]), json!({ "time": null }));
    assert!(captured[5].starts_with("PATCH /calendar/notes/41 HTTP/1.1"), "{}", captured[5]);
    assert_eq!(
        body_of(&captured[5]),
        json!({ "posted": true, "posted_url": "https://www.instagram.com/stories/omnisocials/1234567890" })
    );
    assert!(captured[6].starts_with("DELETE /calendar/notes/n%201%2Fx HTTP/1.1"), "{}", captured[6]);
}

#[tokio::test]
async fn a_teammates_note_is_permission_denied() {
    let (base_url, handle) = spawn_stub(vec![http_response(
        403,
        "Forbidden",
        r#"{"error":{"code":"forbidden","message":"Only the person who made this note can change it."}}"#,
    )]);
    let client = client_for(&base_url);
    let err = client
        .calendar_notes()
        .update("41", UpdateCalendarNoteParams { title: Some("New".into()), ..Default::default() })
        .await
        .unwrap_err();
    match err {
        Error::PermissionDenied { status, code, .. } => {
            assert_eq!(status, 403);
            assert_eq!(code.as_deref(), Some("forbidden"));
        }
        other => panic!("expected PermissionDenied, got {other:?}"),
    }
    handle.join().unwrap();
}

#[tokio::test]
async fn a_dot_id_is_refused_before_sending() {
    let client = client_for("http://127.0.0.1:9");
    for bad in ["", ".", ".."] {
        let err = client.calendar_notes().delete(bad).await.unwrap_err();
        assert!(
            matches!(&err, Error::Validation { code: Some(code), .. } if code == "invalid_path"),
            "{err:?}"
        );
    }
}
