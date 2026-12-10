//! Saved texts: param serialization (an explicit `null` removes the button)
//! and the requests the `saved_texts()` resource sends, against a tiny std
//! `TcpListener` HTTP stub, with the answers read as `SavedText`.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread::JoinHandle;

use omnisocials::{
    Client, CreateSavedTextParams, ListSavedTextsParams, SavedText, SavedTextButton,
    UpdateSavedTextParams,
};
use serde_json::{json, Value};

fn guide_button() -> SavedTextButton {
    SavedTextButton { title: "Get the guide".into(), url: "https://example.com/guide".into() }
}

// ─── Params ──────────────────────────────────────────────────────────────────

#[test]
fn create_params_leave_out_a_missing_button() {
    let first_comment = serde_json::to_value(CreateSavedTextParams {
        kind: "first_comment".into(),
        name: "Links".into(),
        text: "Links in bio".into(),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(first_comment, json!({ "kind": "first_comment", "name": "Links", "text": "Links in bio" }));

    let dm = serde_json::to_value(CreateSavedTextParams {
        kind: "dm".into(),
        name: "Guide DM".into(),
        text: "Here's the guide".into(),
        button: Some(guide_button()),
    })
    .unwrap();
    assert_eq!(
        dm,
        json!({
            "kind": "dm",
            "name": "Guide DM",
            "text": "Here's the guide",
            "button": { "title": "Get the guide", "url": "https://example.com/guide" }
        })
    );
}

#[test]
fn update_params_keep_remove_or_replace_the_button() {
    let kept = serde_json::to_value(UpdateSavedTextParams { name: Some("Guide".into()), ..Default::default() }).unwrap();
    assert_eq!(kept, json!({ "name": "Guide" }));

    let removed = serde_json::to_value(UpdateSavedTextParams { button: Some(None), ..Default::default() }).unwrap();
    assert_eq!(removed, json!({ "button": null }));

    let replaced =
        serde_json::to_value(UpdateSavedTextParams { button: Some(Some(guide_button())), ..Default::default() })
            .unwrap();
    assert_eq!(replaced, json!({ "button": { "title": "Get the guide", "url": "https://example.com/guide" } }));

    assert_eq!(serde_json::to_value(UpdateSavedTextParams::default()).unwrap(), json!({}));
}

// ─── Stub server ─────────────────────────────────────────────────────────────

fn http_response(status: u16, reason: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn no_content() -> String {
    "HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n".to_string()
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

const SAVED: &str = r#"{"id":"12","kind":"dm","name":"Guide DM","text":"Here's the guide\nTap the button below.","button":{"title":"Get the guide","url":"https://example.com/guide"},"created_at":"2026-12-09T10:00:00.000Z","updated_at":"2026-12-09T10:00:00.000Z"}"#;
const CLEARED: &str = r#"{"id":"12","kind":"dm","name":"Guide","text":"Here's the guide: https://example.com/guide","button":null,"created_at":"2026-12-09T10:00:00.000Z","updated_at":"2026-12-09T11:00:00.000Z"}"#;

// ─── Requests ────────────────────────────────────────────────────────────────

#[tokio::test]
async fn saved_texts_resource_sends_each_call() {
    let (base_url, handle) = spawn_stub(vec![
        http_response(200, "OK", &format!(r#"{{"data":[{SAVED}]}}"#)),
        http_response(200, "OK", &format!(r#"{{"data":[{SAVED}]}}"#)),
        http_response(200, "OK", &format!(r#"{{"data":{SAVED}}}"#)),
        http_response(201, "Created", &format!(r#"{{"data":{SAVED}}}"#)),
        http_response(200, "OK", &format!(r#"{{"data":{SAVED}}}"#)),
        http_response(200, "OK", &format!(r#"{{"data":{CLEARED}}}"#)),
        no_content(),
        http_response(200, "OK", &format!(r#"{{"data":{SAVED}}}"#)),
    ]);
    let client = client_for(&base_url);
    let saved = client.saved_texts();

    let list = saved.list(ListSavedTextsParams::default()).await.unwrap();
    saved.list(ListSavedTextsParams { kind: Some("first_comment".into()) }).await.unwrap();
    let one = saved.get("12").await.unwrap();
    let created = saved
        .create(CreateSavedTextParams {
            kind: "dm".into(),
            name: "Guide DM".into(),
            text: "Here's the guide\nTap the button below.".into(),
            button: Some(guide_button()),
        })
        .await
        .unwrap();
    saved.update("12", UpdateSavedTextParams { name: Some("Guide".into()), ..Default::default() }).await.unwrap();
    let cleared = saved
        .update(
            "12",
            UpdateSavedTextParams {
                text: Some("Here's the guide: https://example.com/guide".into()),
                button: Some(None),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let deleted = saved.delete("12").await.unwrap();
    saved.get("a/b").await.unwrap();

    let items: Vec<SavedText> = serde_json::from_value(list["data"].clone()).unwrap();
    assert_eq!(items[0].id, "12");
    assert_eq!(items[0].kind, "dm");
    assert_eq!(items[0].text, "Here's the guide\nTap the button below.");
    assert_eq!(items[0].button, Some(guide_button()));
    assert_eq!(items[0].updated_at.as_deref(), Some("2026-12-09T10:00:00.000Z"));
    assert_eq!(one["data"]["name"], "Guide DM");
    assert_eq!(created["data"]["id"], "12");
    let without: SavedText = serde_json::from_value(cleared["data"].clone()).unwrap();
    assert_eq!(without.button, None);
    assert!(deleted.is_null(), "a 204 resolves to Value::Null");

    let captured = handle.join().unwrap();
    assert!(captured[0].starts_with("GET /saved-texts HTTP/1.1"), "{}", captured[0]);
    assert!(captured[1].starts_with("GET /saved-texts?kind=first_comment HTTP/1.1"), "{}", captured[1]);
    assert!(captured[2].starts_with("GET /saved-texts/12 HTTP/1.1"), "{}", captured[2]);
    assert!(captured[3].starts_with("POST /saved-texts HTTP/1.1"), "{}", captured[3]);
    assert_eq!(
        body_of(&captured[3]),
        json!({
            "kind": "dm",
            "name": "Guide DM",
            "text": "Here's the guide\nTap the button below.",
            "button": { "title": "Get the guide", "url": "https://example.com/guide" }
        })
    );
    assert!(captured[4].starts_with("PATCH /saved-texts/12 HTTP/1.1"), "{}", captured[4]);
    assert_eq!(body_of(&captured[4]), json!({ "name": "Guide" }));
    assert!(captured[5].starts_with("PATCH /saved-texts/12 HTTP/1.1"), "{}", captured[5]);
    assert_eq!(
        body_of(&captured[5]),
        json!({ "text": "Here's the guide: https://example.com/guide", "button": null })
    );
    assert!(captured[6].starts_with("DELETE /saved-texts/12 HTTP/1.1"), "{}", captured[6]);
    assert!(captured[7].starts_with("GET /saved-texts/a%2Fb HTTP/1.1"), "{}", captured[7]);
}
