#![deny(warnings)]
#![forbid(unsafe_code)]

use std::fmt;

use ergonomics_reference::diagnostic_config::{PgConfig, PgSession, PgTls};

struct Endpoint(String);

struct Manual<'a, E>(&'a PgConfig<E>);

impl<E> fmt::Debug for Manual<'_, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PgConfig")
            .field("endpoint", &"[redacted]")
            .field("application_name", &"[redacted]")
            .field("tls", &self.0.tls())
            .field("limits", self.0.limits())
            .field("session", &ManualSession(self.0.session()))
            .finish()
    }
}

struct ManualSession<'a>(&'a PgSession);

impl fmt::Debug for ManualSession<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PgSession")
            .field("statement_timeout_ms", &self.0.statement_timeout_ms)
            .field("tenant", &"[redacted]")
            .finish()
    }
}

fn config(tenant: Option<String>) -> PgConfig<Endpoint> {
    PgConfig::builder()
        .endpoint(Endpoint("CANARY-endpoint".into()))
        .application_name("CANARY-application")
        .session(PgSession {
            statement_timeout_ms: 500,
            tenant,
        })
        .build()
}

#[test]
fn generated_output_matches_authored_policy() {
    let config = config(Some("CANARY-tenant".into()));
    let manual = Manual(&config);
    assert_eq!(format!("{config:?}"), format!("{manual:?}"));
    assert_eq!(format!("{config:#?}"), format!("{manual:#?}"));
    assert!(!format!("{config:#?}").contains("CANARY"));
    assert_eq!(config.endpoint().0, "CANARY-endpoint");
    assert_eq!(config.application_name(), "CANARY-application");
    assert_eq!(config.session().tenant.as_deref(), Some("CANARY-tenant"));
}

#[test]
fn tenant_presence_is_hidden_and_operational_options_remain_visible() {
    let present = config(Some("CANARY".into()));
    let absent = config(None);
    assert_eq!(format!("{present:?}"), format!("{absent:?}"));
    assert_eq!(present.tls(), PgTls::Required);
    assert_eq!(present.limits().max_connections, 8);
    assert_eq!(present.limits().acquire_timeout_ms, 250);
    let debug = format!("{present:?}");
    assert!(debug.contains("tls: Required"));
    assert!(debug.contains("max_connections: 8"));
    assert!(debug.contains("statement_timeout_ms: 500"));
}
