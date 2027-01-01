use ergonomics_reference::diagnostic_config::{PgConfig, PgSession};

fn main() {
    let config = PgConfig::builder()
        .endpoint("postgres://private.example/billing")
        .application_name("billing")
        .session(PgSession {
            statement_timeout_ms: 500,
            tenant: Some("customer-123".into()),
        })
        .build();

    let rendered = format!("{config:#?}");
    assert!(!rendered.contains("private.example"));
    assert!(!rendered.contains("customer-123"));
    println!("{rendered}");
}
