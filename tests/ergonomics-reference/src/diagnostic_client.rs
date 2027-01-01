//! Client diagnostics with selected header names and flattened trust metadata.

use std::{collections::BTreeMap, fmt};

pub enum Trust {
    Platform,
    CustomRoot(Vec<u8>),
    WebPki,
}

pub struct TrustSummary {
    pub explicit_trust_root: bool,
    pub webpki_roots: bool,
}

impl Trust {
    pub fn summary(&self) -> TrustSummary {
        TrustSummary {
            explicit_trust_root: matches!(self, Self::CustomRoot(_)),
            webpki_roots: matches!(self, Self::WebPki),
        }
    }
}

#[derive(ergonomics::Debug)]
#[debug(explicit, non_exhaustive)]
pub struct ClientConfig {
    #[debug(redact)]
    endpoint: String,
    #[debug(summary = BTreeMap::keys, rename = "header_names")]
    headers: BTreeMap<String, String>,
    #[debug(
        summary = Trust::summary,
        flatten(explicit_trust_root, webpki_roots)
    )]
    trust: Trust,
}

impl ClientConfig {
    pub fn new(
        endpoint: impl Into<String>,
        headers: BTreeMap<String, String>,
        trust: Trust,
    ) -> Self {
        Self {
            endpoint: endpoint.into(),
            headers,
            trust,
        }
    }

    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    pub fn headers(&self) -> &BTreeMap<String, String> {
        &self.headers
    }

    pub fn trust(&self) -> &Trust {
        &self.trust
    }

    pub fn handwritten(&self) -> impl fmt::Debug + '_ {
        Handwritten(self)
    }
}

struct Handwritten<'a>(&'a ClientConfig);

impl fmt::Debug for Handwritten<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let config = self.0;
        out.debug_struct("ClientConfig")
            .field("endpoint", &"[redacted]")
            .field("header_names", &config.headers.keys())
            .field(
                "explicit_trust_root",
                &matches!(config.trust, Trust::CustomRoot(_)),
            )
            .field("webpki_roots", &matches!(config.trust, Trust::WebPki))
            .finish_non_exhaustive()
    }
}
