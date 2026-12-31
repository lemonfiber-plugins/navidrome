use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use lemonfiber_adapter_kit::credential::Account;
use lemonfiber_adapter_kit::Kit;
use lemonfiber_contract::adapter::{about_path, ready_path, About};
use lemonfiber_fixtures::http::{Answer, Fake};
use tower::ServiceExt as _;

use super::{about, kit, ADDRESS, DIGEST, RELEASE, UPSTREAM};
use crate::navidrome::Navidrome;

fn a_key() -> String {
    ('e'..='t').collect()
}

fn navidrome(fake: &Arc<Fake>) -> Arc<Navidrome> {
    Arc::new(Navidrome::new(
        fake.clone(),
        ADDRESS,
        Arc::new(Account {
            username: ('q'..='x').collect(),
            password: ('A'..='P').collect(),
        }),
    ))
}

fn metered(fake: &Arc<Fake>) -> Arc<Navidrome> {
    Arc::new(
        Navidrome::new(
            fake.clone(),
            ADDRESS,
            Arc::new(Account {
                username: String::new(),
                password: String::new(),
            }),
        )
        .metered_with(Arc::new("abcd".to_owned())),
    )
}

async fn answered_by(
    fake: &Arc<Fake>,
    method: &str,
    path: &str,
    key: Option<&str>,
    body: &str,
) -> (StatusCode, Vec<u8>) {
    asked_of(kit(a_key(), navidrome(fake)), method, path, key, body).await
}

async fn asked_of(
    kit: Kit,
    method: &str,
    path: &str,
    key: Option<&str>,
    body: &str,
) -> (StatusCode, Vec<u8>) {
    let mut request = Request::builder().method(method).uri(path);
    if let Some(key) = key {
        request = request.header(header::AUTHORIZATION, format!("Bearer {key}"));
    }
    let Ok(request) = request.body(Body::from(body.to_owned())) else {
        return (StatusCode::IM_A_TEAPOT, Vec::new());
    };
    let Ok(response) = kit.router().oneshot(request).await;
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .map(|bytes| bytes.to_vec())
        .unwrap_or_default();
    (status, bytes)
}

fn kind_of(body: &[u8]) -> Option<serde_json::Value> {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|refusal| refusal.get("type").cloned())
}

#[test]
fn it_speaks_the_claim_and_the_media_server_contracts_and_names_the_release_its_recordings_were_taken_from(
) {
    let said = about();
    assert_eq!(said.speaks, ["owner.claim@1", "media.serve@1"]);
    assert_eq!(said.upstream, UPSTREAM);
    assert_eq!(
        said.releases
            .iter()
            .map(|release| (release.version.as_str(), release.digest.as_str()))
            .collect::<Vec<_>>(),
        [(RELEASE, DIGEST)]
    );
}

#[tokio::test]
async fn about_is_answered_under_the_plugin_s_key() {
    let key = a_key();
    let (status, body) = answered_by(&Fake::silent(), "GET", &about_path(), Some(&key), "").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(serde_json::from_slice::<About>(&body).ok(), Some(about()));
}

#[tokio::test]
async fn nothing_is_answered_without_the_key_or_under_another() {
    for key in [None, Some("not-the-plugin-s-key")] {
        for (method, path) in [
            ("POST", "/lemonfiber/owner.claim/v1/claim".to_owned()),
            ("POST", "/lemonfiber/media.serve/v1/rescan".to_owned()),
            ("GET", about_path()),
        ] {
            let fake = Fake::silent();
            assert_eq!(
                answered_by(&fake, method, &path, key, "{}").await.0,
                StatusCode::UNAUTHORIZED
            );
            assert!(fake.requests().is_empty());
        }
    }
}

#[tokio::test]
async fn its_metrics_are_answered_without_the_key_and_not_at_all_where_navidrome_is_silent() {
    let page = "# TYPE media_scans counter\nmedia_scans{success=\"true\"} 1\n";
    let fake = Fake::always(Answer::reply(200, page));
    for (metered, answer) in [
        (navidrome(&fake), (StatusCode::SERVICE_UNAVAILABLE, "")),
        (metered(&fake), (StatusCode::OK, page)),
        (
            metered(&Fake::silent()),
            (StatusCode::SERVICE_UNAVAILABLE, ""),
        ),
    ] {
        let (status, body) = asked_of(kit(a_key(), metered), "GET", "/metrics", None, "").await;
        assert_eq!((status, body.as_slice()), (answer.0, answer.1.as_bytes()));
    }
}

#[tokio::test]
async fn an_unreachable_navidrome_is_answered_as_not_answering() {
    let key = a_key();
    let (status, body) = answered_by(
        &Fake::silent(),
        "POST",
        "/lemonfiber/owner.claim/v1/owner",
        Some(&key),
        "{}",
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(kind_of(&body), Some(serde_json::json!("unavailable")));
}

#[tokio::test]
async fn what_navidrome_has_no_equivalent_for_and_whatever_names_a_member_is_answered_unsupported()
{
    let key = a_key();
    for (operation, asked) in [
        ("signed_in", r#"{"member":"m","device":"d"}"#),
        ("title", r#"{"member":"m","id":"i"}"#),
        ("part_way", r#"{"member":"m","most":1}"#),
        (
            "progressed",
            r#"{"member":"m","id":"i","how_far":{"position":1,"ended":false}}"#,
        ),
        ("sign_out", r#"{"device":"d"}"#),
        ("approve_code", r#"{"member":"m","code":"000000"}"#),
        ("picture", r#"{"member":"m","id":"i","which":"poster"}"#),
        ("holdings", r#"{"member":"m","most":1}"#),
        ("playing", r#"{"member":"m"}"#),
        ("sessions", "{}"),
        ("played", r#"{"since":0,"most":1}"#),
        ("series_held", r#"{"most":1}"#),
        ("refresh", r#"{"id":"i"}"#),
        ("filed_as", r#"{"app":"a"}"#),
        ("mint", r#"{"app":"a"}"#),
        ("dated", r#"{"app":"a"}"#),
        ("answers_to", r#"{"key":"k"}"#),
        ("revoke", r#"{"key":"k"}"#),
        ("astray", r#"{"app":"a"}"#),
        ("account", r#"{"app":"a"}"#),
        ("listed_as", "{}"),
        ("known_proxies", "{}"),
        ("trust_only", r#"{"address":"10.0.0.1"}"#),
        ("allowed_origins", "{}"),
        ("allow_only", r#"{"origin":"https://example.org"}"#),
        (
            "allow_origins",
            r#"{"origins":["https://example.org","https://console.example.org"]}"#,
        ),
        ("restart", "{}"),
        ("declared", "{}"),
        (
            "furnish",
            r#"{"filed":[{"media_type":"music","folder":"/music"}]}"#,
        ),
        (
            "events",
            r#"{"address":"https://lemonfiber:8443/events","pin":"p","key":"k","every":60}"#,
        ),
        ("channels", r#"{"member":"m"}"#),
        ("guide", r#"{"member":"m","hours":12}"#),
        ("tune", r#"{"member":"m","channel":"c"}"#),
        ("untune", r#"{"closes_by":"c"}"#),
    ] {
        let fake = Fake::silent();
        let (status, body) = answered_by(
            &fake,
            "POST",
            &format!("/lemonfiber/media.serve/v1/{operation}"),
            Some(&key),
            asked,
        )
        .await;
        assert_eq!(
            kind_of(&body),
            Some(serde_json::json!("unsupported")),
            "{operation}: {status}"
        );
        assert!(fake.requests().is_empty(), "{operation}");
    }
}

#[tokio::test]
async fn who_claimed_it_is_unsupported_since_its_own_minted_administrator_did() {
    let fake = Fake::silent();
    let (_, body) = answered_by(
        &fake,
        "POST",
        "/lemonfiber/owner.claim/v1/claimed_by",
        Some(&a_key()),
        "{}",
    )
    .await;
    assert_eq!(kind_of(&body), Some(serde_json::json!("unsupported")));
    assert!(fake.requests().is_empty());
}

#[tokio::test]
async fn opting_its_account_out_is_unsupported_since_no_outside_service_holds_it() {
    let fake = Fake::silent();
    let (_, body) = answered_by(
        &fake,
        "POST",
        "/lemonfiber/owner.claim/v1/opt_out",
        Some(&a_key()),
        "{}",
    )
    .await;
    assert_eq!(kind_of(&body), Some(serde_json::json!("unsupported")));
    assert!(fake.requests().is_empty());
}

#[tokio::test]
async fn a_capability_it_does_not_speak_is_refused_as_unknown() {
    let key = a_key();
    let (status, _) = answered_by(
        &Fake::silent(),
        "POST",
        "/lemonfiber/identity.source/v1/household",
        Some(&key),
        "{}",
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn it_is_ready_while_navidrome_says_it_is_up() {
    let key = a_key();
    let up = Fake::always(Answer::reply(200, "."));
    let (status, body) = answered_by(&up, "GET", &ready_path(), Some(&key), "").await;
    assert_eq!(
        (status, body.as_slice()),
        (StatusCode::OK, b"true".as_slice())
    );
    assert!(up
        .requests()
        .iter()
        .all(|asked| asked.url == "http://navidrome:4533/ping"));
    for down in [Fake::silent(), Fake::always(Answer::reply(503, ""))] {
        let (status, body) = answered_by(&down, "GET", &ready_path(), Some(&key), "").await;
        assert_eq!(
            (status, body.as_slice()),
            (StatusCode::OK, b"false".as_slice())
        );
    }
}
