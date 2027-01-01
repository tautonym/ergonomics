use ergonomics_reference::checked_config::{ConfigError, PgConfig, PgSession};
use std::time::Duration;

fn main() -> Result<(), ConfigError> {
    let config = PgConfig::default()
        .with_session(PgSession {
            statement_timeout: Duration::from_secs(10),
            read_only: true,
        })?
        .with_acquire_timeout(Duration::from_millis(500))?
        .with_application_name("billing-worker")?
        .with_metrics_enabled(true);
    println!("{config:?}");
    Ok(())
}
