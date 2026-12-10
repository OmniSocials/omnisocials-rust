//! Serialization tests for the typed param structs: `None` fields must be
//! dropped, unions must serialize untagged, and reserved names must rename.

use std::collections::HashMap;

use omnisocials::{
    AdBudget, AdDraftAd, AdDraftAdSet, AdDraftParams, AdDraftPlatform, AdDraftSchedule, AdDraftTargeting,
    AdMediaFile, AdPlacementMedia, BoostPostParams, CheckMediaParams, Content,
    CreateAutomationParams, CreateHashtagSetParams, CreatePostParams, LaunchAdDraftParams,
    MediaEntry, MediaRefs, ReplyParams, UpdateAdCampaignParams, UpdateAutomationParams, UpdateFolderParams,
    UpdateHashtagSetParams, UpdateMediaParams, UpdatePostParams, UpdateWebhookParams, UserTag,
};
use serde_json::{json, Value};

fn keys(value: &Value) -> Vec<&str> {
    let mut keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    keys
}

#[test]
fn create_post_params_drop_none_fields() {
    let params = CreatePostParams {
        content: "Hello from Rust".into(),
        channels: Some(vec!["instagram".into(), "x".into()]),
        ..Default::default()
    };
    let value = serde_json::to_value(&params).unwrap();
    assert_eq!(keys(&value), vec!["channels", "content"]);
    assert_eq!(value["content"], "Hello from Rust");
    assert_eq!(value["channels"], json!(["instagram", "x"]));
}

#[test]
fn create_post_params_serialize_full_shape() {
    let params = CreatePostParams {
        content: Content::PerPlatform(HashMap::from([
            ("default".to_owned(), "Hello".to_owned()),
            ("x".to_owned(), "Hello X".to_owned()),
        ])),
        channels: Some(vec!["x".into()]),
        scheduled_at: Some("2026-08-01T09:00:00Z".into()),
        media_urls: Some(vec!["https://example.com/a.jpg"].into()),
        r#type: Some("story".into()),
        location_id: Some("1234".into()),
        user_tags: Some(vec![UserTag {
            username: "someone".into(),
            x: 0.5,
            y: 0.25,
            image_index: None,
        }]),
        x: Some(json!({
            "reply_settings": "following",
            "thread_parts": [
                { "text": "part one" },
                { "text": "part two", "media_urls": ["https://example.com/b.jpg"] }
            ]
        })),
        threads: Some(json!({
            "thread_parts": [
                { "text": "part one", "media_urls": ["https://example.com/c.jpg"] },
                { "text": "part two" }
            ],
            "location_id": "17843857450040591",
            "topic_tag": "Build in public"
        })),
        ..Default::default()
    };
    let value = serde_json::to_value(&params).unwrap();

    // `r#type` must serialize as "type".
    assert_eq!(value["type"], "story");
    // Per-platform content is a plain object (untagged).
    assert_eq!(value["content"]["default"], "Hello");
    assert_eq!(value["content"]["x"], "Hello X");
    // Shared media_urls is a plain array (untagged).
    assert_eq!(value["media_urls"], json!(["https://example.com/a.jpg"]));
    // UserTag drops its None image_index.
    assert_eq!(value["user_tags"][0], json!({"username": "someone", "x": 0.5, "y": 0.25}));
    // Platform options pass through verbatim.
    assert_eq!(value["x"]["thread_parts"][1]["text"], "part two");
    assert_eq!(value["threads"]["thread_parts"][0]["media_urls"][0], "https://example.com/c.jpg");
    assert_eq!(value["threads"]["thread_parts"][1]["text"], "part two");
    assert_eq!(value["threads"]["location_id"], "17843857450040591");
    assert_eq!(value["threads"]["topic_tag"], "Build in public");
    // Unset platform blocks are absent, not null.
    assert!(value.get("instagram").is_none());
    assert!(value.get("google_business").is_none());
}

#[test]
fn create_post_params_linkedin_poll_serializes() {
    let params = CreatePostParams {
        content: "Which do you prefer?".into(),
        channels: Some(vec!["linkedin".into()]),
        linkedin_poll: Some(json!({
            "question": "Which do you prefer?",
            "options": ["Coffee", "Tea"],
            "duration": "ONE_DAY"
        })),
        ..Default::default()
    };
    let value = serde_json::to_value(&params).unwrap();
    assert_eq!(value["linkedin_poll"]["question"], "Which do you prefer?");
    assert_eq!(value["linkedin_poll"]["options"], json!(["Coffee", "Tea"]));
    assert_eq!(value["linkedin_poll"]["duration"], "ONE_DAY");
}

#[test]
fn media_refs_per_platform_serializes_as_object() {
    let refs: MediaRefs =
        HashMap::from([("instagram".to_owned(), vec!["id1".to_owned(), "id2".to_owned()])]).into();
    assert_eq!(serde_json::to_value(&refs).unwrap(), json!({"instagram": ["id1", "id2"]}));
}

#[test]
fn media_entries_serialize_with_alt_text() {
    // A plain entry and an alt-carrying entry mix in one shared list.
    let refs: MediaRefs = vec![
        MediaEntry::from("https://example.com/plain.jpg"),
        MediaEntry::Url {
            url: "https://example.com/harbor.jpg".into(),
            alt: Some("A sailboat at sunrise".into()),
        },
    ]
    .into();
    assert_eq!(
        serde_json::to_value(&refs).unwrap(),
        json!([
            "https://example.com/plain.jpg",
            {"url": "https://example.com/harbor.jpg", "alt": "A sailboat at sunrise"}
        ])
    );

    // Id entries drop a None alt (plain object with just the id).
    let ids: MediaRefs = vec![MediaEntry::Id { id: "42".into(), alt: None }].into();
    assert_eq!(serde_json::to_value(&ids).unwrap(), json!([{"id": "42"}]));
}

#[test]
fn update_post_params_default_is_empty_object() {
    let value = serde_json::to_value(UpdatePostParams::default()).unwrap();
    assert_eq!(value, json!({}));
}

#[test]
fn post_params_draft_false_survives() {
    // A planned draft is scheduled with draft: false, so the false must be
    // sent; only None is skipped.
    let update = serde_json::to_value(UpdatePostParams {
        draft: Some(false),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(update, json!({ "draft": false }));
    let create = serde_json::to_value(CreatePostParams {
        content: "Proposed for Friday".into(),
        scheduled_at: Some("2026-08-01T09:00:00Z".into()),
        draft: Some(true),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(create["draft"], true);
}

#[test]
fn post_params_media_fit_is_a_per_channel_map() {
    let mut media_fit = std::collections::HashMap::new();
    media_fit.insert("instagram".to_owned(), "keep".to_owned());
    media_fit.insert("pinterest".to_owned(), "crop".to_owned());
    let update = serde_json::to_value(UpdatePostParams {
        media_fit: Some(media_fit.clone()),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(update, json!({ "media_fit": { "instagram": "keep", "pinterest": "crop" } }));
    let create = serde_json::to_value(CreatePostParams {
        content: "Tall product shot".into(),
        media_fit: Some(media_fit),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(create["media_fit"]["instagram"], "keep");
    // None is skipped, like every other optional field.
    let bare = serde_json::to_value(UpdatePostParams::default()).unwrap();
    assert!(bare.get("media_fit").is_none());
}

#[test]
fn update_post_params_link_card_fields() {
    // link_url + link_title set the card; the fields left None are omitted.
    let set = serde_json::to_value(UpdatePostParams {
        link_url: Some(Some("https://example.com/blog/new-feature".into())),
        link_title: Some(Some("New feature".into())),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        set,
        json!({ "link_url": "https://example.com/blog/new-feature", "link_title": "New feature" })
    );

    // Some(None) => explicit JSON null, which removes the card.
    let removed = serde_json::to_value(UpdatePostParams { link_url: Some(None), ..Default::default() }).unwrap();
    assert_eq!(removed, json!({ "link_url": null }));
}

#[test]
fn update_post_params_thread_parts_null_survives() {
    let params = UpdatePostParams {
        x: Some(json!({"thread_parts": null})),
        threads: Some(json!({"thread_parts": null, "location_id": null, "topic_tag": null})),
        ..Default::default()
    };
    let value = serde_json::to_value(&params).unwrap();
    // The explicit null must survive so the API clears thread mode.
    assert!(value["x"].get("thread_parts").is_some());
    assert!(value["x"]["thread_parts"].is_null());
    assert!(value["threads"].get("thread_parts").is_some());
    assert!(value["threads"]["thread_parts"].is_null());
    // Same for location_id: the explicit null clears the Threads location tag.
    assert!(value["threads"].get("location_id").is_some());
    assert!(value["threads"]["location_id"].is_null());
    // And topic_tag: the explicit null removes the Threads topic.
    assert!(value["threads"].get("topic_tag").is_some());
    assert!(value["threads"]["topic_tag"].is_null());
}

#[test]
fn update_post_params_linkedin_poll_null_clears() {
    // Some(Value::Null) => explicit top-level JSON null (clears the poll).
    let cleared = serde_json::to_value(UpdatePostParams {
        linkedin_poll: Some(Value::Null),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(cleared, json!({"linkedin_poll": null}));

    // None => omitted entirely (existing poll untouched).
    let untouched = serde_json::to_value(UpdatePostParams::default()).unwrap();
    assert!(untouched.get("linkedin_poll").is_none());

    // Some(object) => sets/replaces the poll.
    let set = serde_json::to_value(UpdatePostParams {
        linkedin_poll: Some(json!({
            "question": "New flavor?",
            "options": ["Yes", "No"],
            "duration": "THREE_DAYS"
        })),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(set["linkedin_poll"]["duration"], "THREE_DAYS");
}

#[test]
fn update_post_params_discord_merge_and_null() {
    // A key set to null removes that Discord option; the rest merges.
    let merge = serde_json::to_value(UpdatePostParams {
        discord: Some(json!({"poll": null, "silent": true})),
        ..Default::default()
    })
    .unwrap();
    assert!(merge["discord"]["poll"].is_null());
    assert_eq!(merge["discord"]["silent"], true);

    // Some(Value::Null) => "discord": null, which removes every option.
    let removed = serde_json::to_value(UpdatePostParams {
        discord: Some(Value::Null),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(removed, json!({"discord": null}));

    // None => omitted (stored options untouched).
    let untouched = serde_json::to_value(UpdatePostParams::default()).unwrap();
    assert!(untouched.get("discord").is_none());
}

#[test]
fn update_media_params_double_option_folder_id() {
    // None => omitted entirely.
    let untouched = serde_json::to_value(UpdateMediaParams::default()).unwrap();
    assert_eq!(untouched, json!({}));

    // Some(None) => explicit JSON null (move to root).
    let to_root = serde_json::to_value(UpdateMediaParams {
        name: None,
        folder_id: Some(None),
    })
    .unwrap();
    assert_eq!(to_root, json!({"folder_id": null}));

    // Some(Some(id)) => the id.
    let to_folder = serde_json::to_value(UpdateMediaParams {
        name: Some("hero-v2".into()),
        folder_id: Some(Some("12".into())),
    })
    .unwrap();
    assert_eq!(to_folder, json!({"name": "hero-v2", "folder_id": "12"}));
}

#[test]
fn update_folder_params_double_option_parent_id() {
    let to_top = serde_json::to_value(UpdateFolderParams {
        name: None,
        parent_id: Some(None),
    })
    .unwrap();
    assert_eq!(to_top, json!({"parent_id": null}));
}

#[test]
fn check_media_params_drop_none() {
    let by_size = serde_json::to_value(CheckMediaParams {
        size_bytes: Some(300_000_000),
        mime: Some("video/quicktime".into()),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(by_size, json!({"size_bytes": 300_000_000u64, "mime": "video/quicktime"}));
}

#[test]
fn hashtag_set_params_serialize_both_shapes() {
    // Create: hashtags as a list of tags.
    let created = serde_json::to_value(CreateHashtagSetParams {
        name: "Launch".into(),
        hashtags: vec!["saas", "startup"].into(),
    })
    .unwrap();
    assert_eq!(created, json!({"name": "Launch", "hashtags": ["saas", "startup"]}));

    // Update: hashtags as one string; None fields are dropped.
    let updated = serde_json::to_value(UpdateHashtagSetParams {
        name: None,
        hashtags: Some("#a #b".into()),
    })
    .unwrap();
    assert_eq!(updated, json!({"hashtags": "#a #b"}));
}

#[test]
fn automation_params_serialize() {
    // Create: actions is required, None fields are dropped.
    let created = serde_json::to_value(CreateAutomationParams {
        post_id: Some("12345".into()),
        trigger: Some(json!({"keywords": ["guide"], "match": "word"})),
        actions: json!({"dm": {"text": "Here is the guide"}}),
        limits: Some(json!({"max_sends": 500})),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        created,
        json!({
            "post_id": "12345",
            "trigger": {"keywords": ["guide"], "match": "word"},
            "actions": {"dm": {"text": "Here is the guide"}},
            "limits": {"max_sends": 500}
        })
    );

    // Update: a pause sends status alone.
    let paused = serde_json::to_value(UpdateAutomationParams {
        status: Some("paused".into()),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(paused, json!({"status": "paused"}));

    // Facebook: platform and facebook_post_id go in the body.
    let facebook = serde_json::to_value(CreateAutomationParams {
        platform: Some("facebook".into()),
        facebook_post_id: Some("111_222".into()),
        actions: json!({"dm": {"text": "Here is the guide"}}),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        facebook,
        json!({
            "platform": "facebook",
            "facebook_post_id": "111_222",
            "actions": {"dm": {"text": "Here is the guide"}}
        })
    );
}

#[test]
fn automation_dm_button_serializes_and_null_removes() {
    // Create with a link button under the DM.
    let created = serde_json::to_value(CreateAutomationParams {
        post_id: Some("12345".into()),
        actions: json!({"dm": {
            "text": "Here is the guide",
            "button": {"title": "Get the guide", "url": "https://example.com/guide"}
        }}),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        created["actions"]["dm"]["button"],
        json!({"title": "Get the guide", "url": "https://example.com/guide"})
    );

    // Update: "button": null removes the stored button and stays in the body.
    let removed = serde_json::to_value(UpdateAutomationParams {
        actions: Some(json!({"dm": {"text": "Here is the guide", "button": null}})),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(removed, json!({"actions": {"dm": {"text": "Here is the guide", "button": null}}}));

    // Left out: no button key, the stored one is kept.
    let kept = serde_json::to_value(UpdateAutomationParams {
        actions: Some(json!({"dm": {"text": "New text"}})),
        ..Default::default()
    })
    .unwrap();
    assert!(kept["actions"]["dm"].get("button").is_none());
}

#[test]
fn post_params_comment_dm_automation_serializes_and_null_removes() {
    let create = serde_json::to_value(CreatePostParams {
        content: "Comment GUIDE".into(),
        comment_dm_automation: Some(json!({
            "trigger": {"keywords": ["guide"]},
            "actions": {"dm": {"text": "Here is the guide"}}
        })),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(create["comment_dm_automation"]["actions"]["dm"]["text"], "Here is the guide");

    // On update, json!(null) removes the automation; None leaves it out.
    let remove = serde_json::to_value(UpdatePostParams {
        comment_dm_automation: Some(Value::Null),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(remove, json!({"comment_dm_automation": null}));
    let untouched = serde_json::to_value(UpdatePostParams::default()).unwrap();
    assert!(untouched.get("comment_dm_automation").is_none());
}

#[test]
fn create_post_params_hashtag_fields_serialize() {
    let params = CreatePostParams {
        content: "Launch day!".into(),
        channels: Some(vec!["instagram".into(), "x".into()]),
        hashtag_set: Some("Launch".into()),
        hashtag_placement: Some("first_comment".into()),
        hashtag_platforms: Some(vec!["instagram".into()]),
        ..Default::default()
    };
    let value = serde_json::to_value(&params).unwrap();
    assert_eq!(value["hashtag_set"], "Launch");
    assert_eq!(value["hashtag_placement"], "first_comment");
    assert_eq!(value["hashtag_platforms"], json!(["instagram"]));
    // Unset hashtag_set_id is absent, not null.
    assert!(value.get("hashtag_set_id").is_none());
}

#[test]
fn update_webhook_params_drop_none() {
    let value = serde_json::to_value(UpdateWebhookParams {
        is_active: Some(false),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(value, json!({"is_active": false}));
}

#[test]
fn ad_draft_params_serialize() {
    let draft = serde_json::to_value(AdDraftParams {
        objective: "traffic".into(),
        platforms: vec![
            "meta".into(),
            AdDraftPlatform::Detailed {
                platform: "linkedin".into(),
                budget_amount: Some(15.0),
                ad_account_id: Some("12".into()),
                settings: None,
            },
        ],
        budget: AdBudget { amount: 10.0, currency: "EUR".into(), ..Default::default() },
        // No days: sent as null, the ad runs until it is stopped.
        schedule: Some(AdDraftSchedule { duration_days: None, start_at: None }),
        targeting: AdDraftTargeting { countries: vec!["NL".into()], ..Default::default() },
        ads: vec![AdDraftAd {
            media: vec![AdMediaFile {
                url: "https://example.com/sale.mp4".into(),
                r#type: "video".into(),
                duration: Some(12.5),
                ..Default::default()
            }],
            primary_text: "30% off".into(),
            cta: Some("shop_now".into()),
            link: "https://example.com".into(),
            placement_media: Some(AdPlacementMedia {
                stories_reels: Some(AdMediaFile {
                    url: "https://example.com/sale-9x16.mp4".into(),
                    r#type: "video".into(),
                    ..Default::default()
                }),
            }),
            ..Default::default()
        }],
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        draft,
        json!({
            "objective": "traffic",
            "platforms": ["meta", {"platform": "linkedin", "budget_amount": 15.0, "ad_account_id": "12"}],
            "budget": {"amount": 10.0, "currency": "EUR"},
            "schedule": {"duration_days": null},
            "targeting": {"countries": ["NL"]},
            "ads": [{
                "media": [{"url": "https://example.com/sale.mp4", "type": "video", "duration": 12.5}],
                "primary_text": "30% off",
                "cta": "shop_now",
                "link": "https://example.com",
                "placement_media": {"stories_reels": {"url": "https://example.com/sale-9x16.mp4", "type": "video"}}
            }]
        })
    );
}

#[test]
fn ad_draft_schedule_start_at_has_three_states() {
    // Some(Some(..)) sets the planned start.
    let set = serde_json::to_value(AdDraftSchedule {
        duration_days: Some(7),
        start_at: Some(Some("2026-12-10T07:00:00-05:00".into())),
    })
    .unwrap();
    assert_eq!(set, json!({"duration_days": 7, "start_at": "2026-12-10T07:00:00-05:00"}));

    // Some(None) sends null and removes it.
    let removed = serde_json::to_value(AdDraftSchedule { duration_days: Some(7), start_at: Some(None) }).unwrap();
    assert_eq!(removed, json!({"duration_days": 7, "start_at": null}));

    // None leaves the key out and keeps the draft's planned start.
    let kept = serde_json::to_value(AdDraftSchedule { duration_days: Some(7), ..Default::default() }).unwrap();
    assert_eq!(kept, json!({"duration_days": 7}));
    assert!(kept.get("start_at").is_none());
}

#[test]
fn ad_draft_tracking_tags_is_left_out_unless_set() {
    let base = || AdDraftParams {
        objective: "traffic".into(),
        platforms: vec!["meta".into()],
        budget: AdBudget { amount: 10.0, currency: "EUR".into(), ..Default::default() },
        ..Default::default()
    };

    // None leaves the key out: the draft keeps its choice (a new draft: on).
    let kept = serde_json::to_value(base()).unwrap();
    assert!(kept.get("tracking_tags").is_none());

    // Some(false) switches the utm tags off for this draft.
    let off = serde_json::to_value(AdDraftParams { tracking_tags: Some(false), ..base() }).unwrap();
    assert_eq!(off["tracking_tags"], json!(false));
}

#[test]
fn ad_draft_batch_id_is_left_out_unless_set() {
    let base = || AdDraftParams {
        objective: "traffic".into(),
        platforms: vec!["meta".into()],
        budget: AdBudget { amount: 10.0, currency: "EUR".into(), ..Default::default() },
        ..Default::default()
    };

    // None leaves the key out: the draft starts a new review.
    assert!(serde_json::to_value(base()).unwrap().get("batch_id").is_none());

    // Some(id) joins the review of an earlier draft of the task.
    let joined = serde_json::to_value(AdDraftParams {
        batch_id: Some("0b7d4c1e-5a2f-4e8b-9c3d-7f6a5e4d3c2b".into()),
        ..base()
    })
    .unwrap();
    assert_eq!(joined["batch_id"], json!("0b7d4c1e-5a2f-4e8b-9c3d-7f6a5e4d3c2b"));
}

#[test]
fn ad_draft_ad_sets_serialize_and_leave_the_empty_ads_out() {
    let ad = |text: &str| AdDraftAd {
        media: vec![AdMediaFile { url: "https://example.com/a.jpg".into(), r#type: "image".into(), ..Default::default() }],
        primary_text: text.into(),
        link: "https://example.com".into(),
        ..Default::default()
    };
    let base = || AdDraftParams {
        objective: "traffic".into(),
        platforms: vec!["meta".into()],
        budget: AdBudget { amount: 10.0, currency: "EUR".into(), ..Default::default() },
        ..Default::default()
    };

    // None leaves ad_sets out, and an empty flat ads list is left out too.
    let plain = serde_json::to_value(base()).unwrap();
    assert!(plain.get("ad_sets").is_none());
    assert!(plain.get("ads").is_none());

    // The flat form still sends its ads.
    let flat = serde_json::to_value(AdDraftParams { ads: vec![ad("30% off")], ..base() }).unwrap();
    assert_eq!(flat["ads"][0]["primary_text"], json!("30% off"));

    // Two ad sets, each with its name, its own amount and one ad.
    let sets = serde_json::to_value(AdDraftParams {
        ad_sets: Some(vec![
            AdDraftAdSet { name: Some("Price".into()), budget_amount: Some(10.0), ads: vec![ad("30% off")], ..Default::default() },
            AdDraftAdSet {
                key: Some("5f0c2d1e-0000-4000-8000-000000000002".into()),
                name: Some("Story".into()),
                budget_amounts: Some(HashMap::from([("tiktok".to_string(), 20.0)])),
                ads: vec![ad("How Anna found her coat")],
                ..Default::default()
            },
        ]),
        ..base()
    })
    .unwrap();
    assert!(sets.get("ads").is_none());
    assert_eq!(
        sets["ad_sets"],
        json!([
            {
                "name": "Price",
                "budget_amount": 10.0,
                "ads": [{"media": [{"url": "https://example.com/a.jpg", "type": "image"}], "primary_text": "30% off", "link": "https://example.com"}]
            },
            {
                "key": "5f0c2d1e-0000-4000-8000-000000000002",
                "name": "Story",
                "budget_amounts": {"tiktok": 20.0},
                "ads": [{"media": [{"url": "https://example.com/a.jpg", "type": "image"}], "primary_text": "How Anna found her coat", "link": "https://example.com"}]
            }
        ])
    );
}

#[test]
fn ad_money_params_serialize() {
    let boost = serde_json::to_value(BoostPostParams {
        post_id: "12345".into(),
        ad_account_id: "12".into(),
        budget: AdBudget { r#type: Some("daily".into()), amount: 5.0, currency: "EUR".into() },
        targeting: Some(json!({"countries": ["NL"]})),
        creative: Some(json!({"spark_auth_code": "spark"})),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        boost,
        json!({
            "post_id": "12345",
            "ad_account_id": "12",
            "budget": {"type": "daily", "amount": 5.0, "currency": "EUR"},
            "targeting": {"countries": ["NL"]},
            "creative": {"spark_auth_code": "spark"}
        })
    );

    // A per campaign launch confirmation.
    let mut amounts = HashMap::new();
    amounts.insert("7".to_owned(), 10.0);
    let launch = serde_json::to_value(LaunchAdDraftParams {
        confirm_budget_amounts: Some(amounts),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(launch, json!({"confirm_budget_amounts": {"7": 10.0}}));

    // A rename sends the name alone.
    let renamed = serde_json::to_value(UpdateAdCampaignParams {
        name: Some("Spring".into()),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(renamed, json!({"name": "Spring"}));
}

#[test]
fn ad_parity_fields_serialize() {
    // A network's settings and its own targeting on a draft (2026-11-05).
    let draft = serde_json::to_value(AdDraftParams {
        objective: "lead_generation".into(),
        platforms: vec![AdDraftPlatform::Detailed {
            platform: "meta".into(),
            budget_amount: None,
            ad_account_id: None,
            settings: Some(json!({"lead_form_id": "lf-9", "meta": {"budget_level": "campaign"}})),
        }],
        budget: AdBudget { amount: 10.0, currency: "EUR".into(), ..Default::default() },
        targeting: AdDraftTargeting {
            countries: vec!["NL".into()],
            networks: Some(json!({"meta": {"include": {"interest": [{"id": "6003", "name": "Yoga"}]}}})),
            ..Default::default()
        },
        ..Default::default()
    })
    .unwrap();
    assert_eq!(draft["platforms"][0], json!({"platform": "meta", "settings": {"lead_form_id": "lf-9", "meta": {"budget_level": "campaign"}}}));
    assert_eq!(draft["targeting"]["networks"]["meta"]["include"]["interest"][0]["id"], "6003");

    let update = serde_json::to_value(UpdateAdCampaignParams {
        settings: Some(json!({"optimization": {"bidding": {"strategy": "cost_cap", "amount": 4.5}}})),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(update, json!({"settings": {"optimization": {"bidding": {"strategy": "cost_cap", "amount": 4.5}}}}));
}

#[test]
fn reply_params_send_mention_author_only_when_set() {
    let params = ReplyParams {
        text: "Thanks!".into(),
        message_id: Some("104970331".into()),
        mention_author: Some(true),
        ..Default::default()
    };
    let value = serde_json::to_value(&params).unwrap();
    assert_eq!(keys(&value), vec!["mention_author", "message_id", "text"]);
    assert_eq!(value["mention_author"], json!(true));

    let plain = ReplyParams {
        text: "Thanks!".into(),
        ..Default::default()
    };
    let value = serde_json::to_value(&plain).unwrap();
    assert_eq!(keys(&value), vec!["text"]);
}
