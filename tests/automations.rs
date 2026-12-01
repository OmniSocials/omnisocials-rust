//! Requests of `automations().results`, `automations().event_story` and the
//! `filter` and `outcome` of `automations().list_events`, against a one-shot
//! std `TcpListener` stub.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread::JoinHandle;

use omnisocials::{AutomationResultsParams, Client, ListAutomationEventsParams};

/// Serve one canned JSON 200 per connection and capture each request line.
fn spawn_stub(bodies: Vec<&'static str>) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub listener");
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    let handle = std::thread::spawn(move || {
        let mut captured = Vec::new();
        for body in bodies {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut raw = Vec::new();
            let mut buf = [0u8; 16 * 1024];
            loop {
                let n = stream.read(&mut buf).expect("read request");
                if n == 0 {
                    break;
                }
                raw.extend_from_slice(&buf[..n]);
                if raw.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
            let request = String::from_utf8_lossy(&raw).to_string();
            captured.push(request.lines().next().unwrap_or_default().to_string());
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(response.as_bytes()).expect("write response");
            stream.flush().ok();
        }
        captured
    });
    (base_url, handle)
}

fn client_for(base_url: &str) -> Client {
    Client::builder()
        .api_key("omsk_test_stub_key")
        .base_url(base_url)
        .max_retries(0)
        .build()
        .expect("build client")
}

const RESULTS: &str = r#"{"data":{"period":"7d","from":"2026-11-22T10:00:00.000Z","to":"2026-11-29T10:00:00.000Z","unit":"day","time_zone":"Europe/Amsterdam","steps":{"commented":40,"got_dm":36,"tapped":30,"got_link":29,"followed":4,"linked":29,"clicked":17,"follow_ups":12,"follow_up_clicked":5,"answered":8,"variants":6,"public_replies":35},"comments":52,"not_sent":[{"label":"Already got the DM","outcome":"skipped","count":3}],"series":[{"day":"2026-11-23","sent":5,"clicked":2,"commented":7,"answered":1,"not_sent":1,"tapped":4,"got_link":4,"follow_ups":2}],"posts":[{"post_id":"88123","day":"2026-11-21","platform":"instagram","kind":"reel","title":"Comment GUIDE","thumbnail":null}]}}"#;

const STORY: &str = r#"{"data":{"event_id":"5521","event":{"id":"5521","outcome":"sent","kind":"comment"},"kind":"comment","said":"GUIDE please","post":{"caption":"Comment GUIDE","thumbnail":null},"dm":{"text":"Here is the guide","button":"Get the guide"},"messages":[{"id":"9","direction":"outgoing","text":"Here is the guide","at":"2026-11-23T10:00:00.000Z","automation":true}]}}"#;

#[tokio::test]
async fn results_sends_period_and_time_zone_and_encodes_the_id() {
    let (base_url, handle) = spawn_stub(vec![RESULTS, RESULTS]);
    let client = client_for(&base_url);

    let results = client
        .automations()
        .results(
            "a/b",
            AutomationResultsParams {
                period: Some("7d".into()),
                time_zone: Some("Europe/Amsterdam".into()),
            },
        )
        .await
        .unwrap();
    assert_eq!(results["data"]["steps"]["got_dm"], 36);
    assert_eq!(results["data"]["series"][0]["clicked"], 2);
    assert_eq!(results["data"]["series"][0]["not_sent"], 1);
    assert_eq!(results["data"]["posts"][0]["post_id"], "88123");

    client
        .automations()
        .results("41", AutomationResultsParams::default())
        .await
        .unwrap();

    let captured = handle.join().unwrap();
    assert_eq!(
        captured[0],
        "GET /automations/a%2Fb/results?period=7d&time_zone=Europe%2FAmsterdam HTTP/1.1"
    );
    assert_eq!(captured[1], "GET /automations/41/results HTTP/1.1");
}

#[tokio::test]
async fn results_refuses_dot_and_empty_ids() {
    // Port 9 is closed: a refused id answers invalid_path without a connection.
    let client = client_for("http://127.0.0.1:9");
    for bad in ["", ".", ".."] {
        let err = client
            .automations()
            .results(bad, AutomationResultsParams::default())
            .await
            .expect_err("a dot or empty id is refused");
        assert_eq!(err.code(), Some("invalid_path"), "{bad:?}: {err}");
    }
}

#[tokio::test]
async fn list_events_sends_the_filter() {
    let events = r#"{"data":[],"counts":{"clicked":0,"answered":0},"pagination":{"total":0,"limit":25,"offset":0}}"#;
    let (base_url, handle) = spawn_stub(vec![events, events]);
    let client = client_for(&base_url);

    client
        .automations()
        .list_events(
            "41",
            ListAutomationEventsParams {
                outcome: Some("sent".into()),
                filter: Some("clicked".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    client
        .automations()
        .list_events(
            "41",
            ListAutomationEventsParams {
                filter: Some("answered".into()),
                limit: Some(10),
                ..Default::default()
            },
        )
        .await
        .unwrap();

    let captured = handle.join().unwrap();
    assert_eq!(captured[0], "GET /automations/41/events?outcome=sent&filter=clicked HTTP/1.1");
    assert_eq!(captured[1], "GET /automations/41/events?filter=answered&limit=10 HTTP/1.1");
}

#[tokio::test]
async fn list_events_sends_outcome_not_sent() {
    let events = r#"{"data":[],"counts":{"clicked":0,"answered":0},"pagination":{"total":0,"limit":25,"offset":0}}"#;
    let (base_url, handle) = spawn_stub(vec![events]);
    let client = client_for(&base_url);

    client
        .automations()
        .list_events(
            "41",
            ListAutomationEventsParams {
                outcome: Some("not_sent".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();

    let captured = handle.join().unwrap();
    assert_eq!(captured[0], "GET /automations/41/events?outcome=not_sent HTTP/1.1");
}

#[tokio::test]
async fn event_story_encodes_both_ids() {
    let (base_url, handle) = spawn_stub(vec![STORY, STORY, STORY]);
    let client = client_for(&base_url);

    let story = client.automations().event_story("41", "5521").await.unwrap();
    assert_eq!(story["data"]["event_id"], "5521");
    assert_eq!(story["data"]["messages"][0]["automation"], true);
    assert_eq!(story["data"]["dm"]["button"], "Get the guide");
    client.automations().event_story("a/b", "5521").await.unwrap();
    client.automations().event_story("41", "55/21").await.unwrap();

    let captured = handle.join().unwrap();
    assert_eq!(captured[0], "GET /automations/41/events/5521/story HTTP/1.1");
    assert_eq!(captured[1], "GET /automations/a%2Fb/events/5521/story HTTP/1.1");
    assert_eq!(captured[2], "GET /automations/41/events/55%2F21/story HTTP/1.1");
}

#[tokio::test]
async fn event_story_refuses_dot_and_empty_ids() {
    // Port 9 is closed: a refused id answers invalid_path without a connection.
    let client = client_for("http://127.0.0.1:9");
    for bad in ["", ".", ".."] {
        let err = client
            .automations()
            .event_story(bad, "5521")
            .await
            .expect_err("a dot or empty automation id is refused");
        assert_eq!(err.code(), Some("invalid_path"), "{bad:?}: {err}");
        let err = client
            .automations()
            .event_story("41", bad)
            .await
            .expect_err("a dot or empty event id is refused");
        assert_eq!(err.code(), Some("invalid_path"), "{bad:?}: {err}");
    }
}
