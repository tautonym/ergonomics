//! Optional client configuration with borrowed views and a small public API.
//!
//! ```
//! use ergonomics_reference::optional_views::{ClientOptions, Limits};
//!
//! let options = ClientOptions::builder()
//!     .application_name("billing")
//!     .limits(Limits { max_in_flight: 16 })
//!     .credential("private-token")
//!     .build();
//! assert_eq!(options.application_name(), Some("billing"));
//! assert_eq!(options.limits().unwrap().max_in_flight, 16);
//! assert!(options.preview().has_credentials);
//! assert!(!format!("{options:?}").contains("private-token"));
//! ```

#[derive(Debug, PartialEq, Eq)]
pub struct Limits {
    pub max_in_flight: usize,
}

#[derive(ergonomics::Builder, ergonomics::Access, ergonomics::Debug)]
#[debug(explicit)]
pub struct ClientOptions {
    #[builder(into)]
    #[get(option_deref)]
    #[into(vis = pub(crate))]
    #[debug(show)]
    application_name: Option<String>,
    #[get(option_ref)]
    #[debug(show)]
    limits: Option<Limits>,
    #[builder(into)]
    #[get(option_deref, vis = pub(crate))]
    #[debug(redact)]
    credential: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RequestPreview<'a> {
    pub application_name: Option<&'a str>,
    pub max_in_flight: Option<usize>,
    pub has_credentials: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ClientSummary {
    pub application_name: Option<String>,
    pub max_in_flight: Option<usize>,
}

impl ClientOptions {
    /// Borrows display metadata while exposing only credential presence.
    pub fn preview(&self) -> RequestPreview<'_> {
        RequestPreview {
            application_name: self.application_name(),
            max_in_flight: self.limits().map(|limits| limits.max_in_flight),
            has_credentials: self.credential().is_some(),
        }
    }

    /// Retains diagnostic metadata and drops the remaining configuration.
    pub fn into_summary(self) -> ClientSummary {
        let max_in_flight = self.limits().map(|limits| limits.max_in_flight);
        ClientSummary {
            application_name: self.into_application_name(),
            max_in_flight,
        }
    }
}
