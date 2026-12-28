//! What Navidrome says of its library in its metrics, asked with the password lemonfiber
//! minted for them and passed on without what it says of who asked it for what.

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use lemonfiber_adapter_kit::exporting::passed_on;
use lemonfiber_ports::http::Method;

use super::Navidrome;

/// Each series passed on, and no other.
pub const SERIES: [&str; 3] = ["db_model_totals", "media_scan_last", "media_scans"];

const METRICS: &str = "/metrics";

const AUTHORIZATION: &str = "Authorization";

/// The name Navidrome takes with the password of its metrics.
const READER: &str = "navidrome";

/// The most a page of Navidrome's may hold, in bytes.
const MOST: usize = 1024 * 1024;

impl Navidrome {
    /// The lines of Navidrome's metrics that are of [`SERIES`], or none where it holds no
    /// password for them, did not answer or answered none of them.
    pub async fn metrics(&self) -> Option<String> {
        let password = self.metrics_password.as_ref()?.key().ok()?;
        let mut request = self.request(Method::Get, METRICS, None, None);
        request.headers.push((
            AUTHORIZATION.to_owned(),
            format!("Basic {}", STANDARD.encode(format!("{READER}:{password}"))),
        ));
        let fetched = self.http.fetch(&request, MOST).await.ok()?;
        let page = fetched
            .is_success()
            .then_some(fetched.bytes)
            .flatten()
            .and_then(|bytes| String::from_utf8(bytes).ok())?;
        passed_on(&page, &SERIES)
    }
}
