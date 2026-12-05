//! `GET /analytics/overview` since 2026-12-05: `timezone` and
//! `include_outside_posts` in the query, the new fields in the answer, and
//! `invalid_timezone` as `Error::Validation`. Runs against a tiny std
//! `TcpListener` HTTP stub.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread::JoinHandle;

use omnisocials::{AnalyticsOverviewParams, Client, Error};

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
                if raw.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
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
        .api_key("omsk_test_stub_key")
        .base_url(base_url)
        .max_retries(0)
        .build()
        .expect("build client")
}

const OVERVIEW: &str = r#"{"data":{"total_posts":2,"total_platforms":1,"total_engagement":51,"total_impressions":1300,
"average_engagement_rate":3.92,"top_performing_platform":"instagram","platform_breakdown":{},
"totals":{"posts":2,"impressions":1300,"reach":null,"engagements":51,"likes":46,"comments":5,"shares":0,"saves":0,"clicks":0,"link_clicks":null,"video_views":1000,"engagement_rate":3.92},
"previous_period":{"start_date":"2026-11-29","end_date":"2026-11-30","totals":{"posts":1,"impressions":500,"reach":200,"engagements":5,"likes":5,"comments":0,"shares":0,"saves":0,"clicks":0,"link_clicks":3,"video_views":0,"engagement_rate":1}},
"followers":{"total":null,"change":0,"previous_change":0},
"series":[{"date":"2026-12-01","posts":1,"impressions":300,"reach":null,"engagements":6,"engagement_rate":2,"followers":0,"followers_change":0},
{"date":"2026-12-02","posts":1,"impressions":1000,"reach":null,"engagements":45,"engagement_rate":4.5,"followers":12840,"followers_change":14}],
"top_posts":[{"id":"11","source":"omnisocials","published_at":"2026-12-02T09:00:00.000Z","type":"reel","text":"Five layouts for a calm feed","channels":["instagram"],"picture":null,"video":true,"impressions":1000,"engagements":45,"engagement_rate":4.5,"app_url":"https://app.omnisocials.com/posts/11","post_url":null}],
"timezone":"Europe/Amsterdam","outside_posts_included":false},
"period":"2026-12-01 to 2026-12-02","start_date":"2026-12-01","end_date":"2026-12-02","current_date":"2026-12-05"}"#;

#[tokio::test]
async fn overview_sends_timezone_and_include_outside_posts() {
    let (base_url, handle) = spawn_stub(vec![
        http_response(200, "OK", OVERVIEW),
        http_response(200, "OK", r#"{"data":{}}"#),
        http_response(200, "OK", r#"{"data":{}}"#),
    ]);
    let client = client_for(&base_url);

    let overview = client
        .analytics()
        .overview(AnalyticsOverviewParams {
            start_date: Some("2026-12-01".into()),
            end_date: Some("2026-12-02".into()),
            timezone: Some("Europe/Amsterdam".into()),
            include_outside_posts: Some(false),
            ..Default::default()
        })
        .await
        .unwrap();
    client
        .analytics()
        .overview(AnalyticsOverviewParams { include_outside_posts: Some(true), ..Default::default() })
        .await
        .unwrap();
    client
        .analytics()
        .overview(AnalyticsOverviewParams { period: Some("7d".into()), ..Default::default() })
        .await
        .unwrap();

    let data = &overview["data"];
    assert_eq!(data["totals"]["posts"], 2);
    assert!(data["totals"]["reach"].is_null());
    assert_eq!(data["previous_period"]["start_date"], "2026-11-29");
    assert_eq!(data["previous_period"]["totals"]["link_clicks"], 3);
    assert!(data["followers"]["total"].is_null());
    assert_eq!(data["series"].as_array().unwrap().len(), 2);
    assert_eq!(data["series"][1]["followers_change"], 14);
    assert_eq!(data["top_posts"][0]["source"], "omnisocials");
    assert_eq!(data["timezone"], "Europe/Amsterdam");
    assert_eq!(data["outside_posts_included"], false);
    assert_eq!(overview["current_date"], "2026-12-05");

    let captured = handle.join().unwrap();
    assert!(
        captured[0].starts_with(
            "GET /analytics/overview?start_date=2026-12-01&end_date=2026-12-02&timezone=Europe%2FAmsterdam&include_outside_posts=false HTTP/1.1"
        ),
        "{}",
        captured[0]
    );
    assert!(captured[1].starts_with("GET /analytics/overview?include_outside_posts=true HTTP/1.1"), "{}", captured[1]);
    assert!(captured[2].starts_with("GET /analytics/overview?period=7d HTTP/1.1"), "{}", captured[2]);
}

#[tokio::test]
async fn an_unknown_timezone_is_a_validation_error() {
    let (base_url, _handle) = spawn_stub(vec![http_response(
        400,
        "Bad Request",
        r#"{"error":{"code":"invalid_timezone","message":"Unknown timezone."}}"#,
    )]);
    let client = client_for(&base_url);
    let err = client
        .analytics()
        .overview(AnalyticsOverviewParams { timezone: Some("Mars/Base".into()), ..Default::default() })
        .await
        .unwrap_err();
    match err {
        Error::Validation { status, code, .. } => {
            assert_eq!(status, 400);
            assert_eq!(code.as_deref(), Some("invalid_timezone"));
        }
        other => panic!("expected Error::Validation, got {other:?}"),
    }
}

// ─── One post's numbers (GET /analytics/posts/:id since 2026-12-05) ─────────

const POST_RESULTS: &str = r#"{"data":{"post_id":"42","platforms":{"instagram":{"platform":"instagram","platform_post_id":"ig1","metrics":{"views":1000,"likes":40,"comments":5,"shares":3},"thread_parts":1,"collected_at":"2026-12-02T09:00:00Z"},"facebook":{"platform":"facebook","platform_post_id":"fb1","metrics":{"likes":12},"thread_parts":1,"collected_at":"2026-12-01T11:00:09Z"}},"post":{"id":"42","type":"reel","text":"Five layouts for a calm feed","picture":"https://cdn.example.com/cover.jpg","video":true,"video_url":null,"channels":["instagram","facebook"],"published_at":"2026-12-01T09:00:00.000Z","app_url":"https://app.omnisocials.com/posts/42","post_urls":{"instagram":"https://www.instagram.com/reel/abc/"}},"totals":{"views":1000,"likes":52,"comments":5,"shares":3,"engagements":60,"engagement_rate":4.8},"platform_totals":{"instagram":{"views":1000,"likes":40,"comments":5,"shares":3,"engagements":48,"engagement_rate":4.8},"facebook":{"views":0,"likes":12,"comments":0,"shares":0,"engagements":12,"engagement_rate":0}},"blocked_platforms":["facebook"],"checks":2,"last_checked_at":"2026-12-02T09:00:00.000Z","series":[{"checked_at":"2026-12-01T11:00:09.000Z","views":800,"likes":42,"comments":4,"shares":0,"engagements":46,"engagement_rate":4.25,"platforms":{"instagram":{"views":800,"likes":30,"comments":4,"shares":0,"engagements":34},"facebook":{"views":0,"likes":12,"comments":0,"shares":0,"engagements":12}}},{"checked_at":"2026-12-02T09:00:00.000Z","views":1000,"likes":52,"comments":5,"shares":3,"engagements":60,"engagement_rate":4.8,"platforms":{"instagram":{"views":1000,"likes":40,"comments":5,"shares":3,"engagements":48},"facebook":{"views":0,"likes":12,"comments":0,"shares":0,"engagements":12}}}]}}"#;

#[tokio::test]
async fn post_returns_the_post_page_numbers() {
    let (base_url, handle) = spawn_stub(vec![http_response(200, "OK", POST_RESULTS)]);
    let client = client_for(&base_url);
    let answer = client.analytics().post("42").await.unwrap();
    let expected: serde_json::Value = serde_json::from_str(POST_RESULTS).unwrap();
    assert_eq!(answer, expected, "the answer comes back untouched");

    let data = &answer["data"];
    assert_eq!(data["post"]["text"], "Five layouts for a calm feed");
    assert!(data["post"]["video_url"].is_null());
    assert_eq!(data["totals"]["views"], 1000);
    assert_eq!(data["totals"]["engagement_rate"], 4.8);
    assert_eq!(data["blocked_platforms"][0], "facebook");
    assert_eq!(data["checks"], 2);
    let series = data["series"].as_array().unwrap();
    assert_eq!(series[0]["platforms"]["instagram"]["likes"], 30);
    let mut last = series.last().unwrap().clone();
    let last = last.as_object_mut().unwrap();
    last.remove("checked_at");
    last.remove("platforms");
    assert_eq!(serde_json::Value::Object(last.clone()), data["totals"], "the last check equals the totals");

    let captured = handle.join().unwrap();
    assert!(captured[0].starts_with("GET /analytics/posts/42 HTTP/1.1"), "{}", captured[0]);
}
