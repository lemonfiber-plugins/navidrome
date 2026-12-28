use std::sync::Arc;

use lemonfiber_fixtures::http::{Answer, Fake};

use super::{navidrome, Missing, BASE};

/// A page of Navidrome's, of an instance a member's client has asked for something.
const PAGE: &str = "# HELP db_model_totals Total number of DB items per model\n\
                    # TYPE db_model_totals gauge\n\
                    db_model_totals{model=\"album\"} 3\n\
                    # HELP http_request_count Request types by status\n\
                    # TYPE http_request_count counter\n\
                    http_request_count{client=\"A phone\",endpoint=\"stream\",method=\"GET\",status=\"200\"} 4\n\
                    # TYPE media_scan_last gauge\n\
                    media_scan_last{success=\"true\"} 1.7e+09\n\
                    # TYPE media_scans counter\n\
                    media_scans{success=\"true\"} 1\n";

const PASSED_ON: &str = "# HELP db_model_totals Total number of DB items per model\n\
                         # TYPE db_model_totals gauge\n\
                         db_model_totals{model=\"album\"} 3\n\
                         # TYPE media_scan_last gauge\n\
                         media_scan_last{success=\"true\"} 1.7e+09\n\
                         # TYPE media_scans counter\n\
                         media_scans{success=\"true\"} 1\n";

#[tokio::test]
async fn what_the_library_holds_is_passed_on_and_what_a_client_asked_is_not() {
    let fake = Fake::always(Answer::reply(200, PAGE));
    let navidrome = navidrome(&fake).metered_with(Arc::new("abcd".to_owned()));
    assert_eq!(navidrome.metrics().await.as_deref(), Some(PASSED_ON));
    let asked: Vec<(String, Vec<(String, String)>)> = fake
        .requests()
        .into_iter()
        .map(|request| (request.url, request.headers))
        .collect();
    assert_eq!(
        asked,
        [(
            format!("{BASE}/metrics"),
            vec![(
                "Authorization".to_owned(),
                "Basic bmF2aWRyb21lOmFiY2Q=".to_owned()
            )]
        )]
    );
}

#[tokio::test]
async fn nothing_is_passed_on_where_navidrome_could_not_be_read() {
    for answer in [
        Answer::unreached("refused"),
        Answer::reply(401, "Unauthorized"),
        Answer::reply(200, "<html></html>"),
        Answer::reply(200, "a".repeat(1024 * 1024 + 1)),
        Answer::Octets {
            status: 200,
            bytes: vec![0xff],
        },
    ] {
        let navidrome = navidrome(&Fake::always(answer)).metered_with(Arc::new("abcd".to_owned()));
        assert_eq!(navidrome.metrics().await, None);
    }
}

#[tokio::test]
async fn navidrome_is_not_asked_where_no_password_is_held() {
    let fake = Fake::always(Answer::reply(200, PAGE));
    assert_eq!(navidrome(&fake).metrics().await, None);
    assert_eq!(
        navidrome(&fake)
            .metered_with(Arc::new(Missing))
            .metrics()
            .await,
        None
    );
    assert!(fake.requests().is_empty());
}
