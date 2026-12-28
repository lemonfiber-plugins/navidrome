//! What this adapter says it is, and the kit that serves its contracts.

use std::sync::Arc;

use lemonfiber_adapter_kit::exporting::{self, Reading};
use lemonfiber_adapter_kit::{Kit, Readiness};
use lemonfiber_contract::adapter::{About, Release};
use lemonfiber_contract::capabilities::{media, owner};

use crate::navidrome::Navidrome;

/// The part of `upstream.json` holding the password of Navidrome's metrics.
pub const METRICS_PASSWORD: &str = "metrics_password";

/// Where Navidrome answers, by its service id and the port it listens on.
pub const ADDRESS: &str = "http://navidrome:4533";

/// The upstream this adapter fronts, as its project names itself.
pub const UPSTREAM: &str = "Navidrome";

include!(concat!(env!("OUT_DIR"), "/fronted.rs"));

/// What this adapter says it is: the contracts it speaks and the release it supports.
#[must_use]
pub fn about() -> About {
    About {
        speaks: vec![
            lemonfiber_contract::spoken(owner::claim::CAPABILITY, owner::claim::MAJOR),
            lemonfiber_contract::spoken(media::serve::CAPABILITY, media::serve::MAJOR),
        ],
        upstream: UPSTREAM.to_owned(),
        releases: vec![Release {
            version: RELEASE.to_owned(),
            digest: DIGEST.to_owned(),
        }],
    }
}

/// The contracts, served from `navidrome` under `key`, ready while Navidrome answers, beside
/// the metrics it passes on from Navidrome.
#[must_use]
pub fn kit(key: String, navidrome: Arc<Navidrome>) -> Kit {
    let asked = Arc::clone(&navidrome);
    let ready: Readiness = Arc::new(move || {
        let asked = Arc::clone(&asked);
        Box::pin(async move { asked.answers().await })
    });
    let metered = Arc::clone(&navidrome);
    let metrics: Reading = Arc::new(move || {
        let metered = Arc::clone(&metered);
        Box::pin(async move { metered.metrics().await })
    });
    Kit::new(key, about())
        .ready_when(ready)
        .answering(exporting::page(metrics))
        .serving(owner::claim::served(Arc::clone(&navidrome)))
        .serving(media::serve::served(navidrome))
}

#[cfg(test)]
mod tests;
