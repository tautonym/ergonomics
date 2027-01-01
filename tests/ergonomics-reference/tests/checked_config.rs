use ergonomics_reference::checked_config::{ConfigError, PgConfig, PgSession};
use std::time::Duration;

#[test]
fn defaults_are_valid_and_selected_views_borrow_the_config() {
    let config = PgConfig::default();
    assert_eq!(config.session().validate(), Ok(()));
    assert_eq!(config.session().statement_timeout, Duration::from_secs(30));
    assert_eq!(config.acquire_timeout(), Duration::from_secs(2));
    assert_eq!(config.application_name(), None);
    assert!(!config.metrics_enabled());
}

#[test]
fn checked_updates_and_direct_flags_compose() -> Result<(), ConfigError> {
    let config = PgConfig::default()
        .with_session(PgSession {
            statement_timeout: Duration::from_secs(10),
            read_only: true,
        })?
        .with_acquire_timeout(Duration::from_millis(500))?
        .with_application_name("billing-worker")?
        .with_metrics_enabled(true);
    assert!(config.session().read_only);
    assert_eq!(config.session().statement_timeout, Duration::from_secs(10));
    assert_eq!(config.acquire_timeout(), Duration::from_millis(500));
    assert_eq!(config.application_name(), Some("billing-worker"));
    assert!(config.metrics_enabled());
    Ok(())
}

#[test]
fn session_checks_are_shared_with_the_consuming_setter() {
    for timeout in [Duration::ZERO, Duration::from_secs(301)] {
        let session = PgSession {
            statement_timeout: timeout,
            read_only: false,
        };
        assert_eq!(session.validate(), Err(ConfigError::StatementTimeout));
        assert_eq!(
            PgConfig::default().with_session(session).unwrap_err(),
            ConfigError::StatementTimeout
        );
    }
    assert!(PgConfig::default()
        .with_session(PgSession {
            statement_timeout: Duration::from_secs(300),
            read_only: false
        })
        .is_ok());
}

#[test]
fn acquisition_limits_check_both_boundaries() {
    for timeout in [Duration::ZERO, Duration::from_secs(61)] {
        assert_eq!(
            PgConfig::default()
                .with_acquire_timeout(timeout)
                .unwrap_err(),
            ConfigError::AcquireTimeout
        );
    }
    for timeout in [Duration::from_nanos(1), Duration::from_secs(60)] {
        assert_eq!(
            PgConfig::default()
                .with_acquire_timeout(timeout)
                .unwrap()
                .acquire_timeout(),
            timeout
        );
    }
}

#[test]
fn optional_names_validate_the_inner_string_without_hidden_normalization() {
    for name in ["", "billing worker", " café", "trailing "] {
        assert_eq!(
            PgConfig::default().with_application_name(name).unwrap_err(),
            ConfigError::ApplicationName
        );
    }
    assert!(PgConfig::default()
        .with_application_name("a".repeat(65))
        .is_err());
    let name = "a".repeat(64);
    let config = PgConfig::default()
        .with_application_name(name.as_str())
        .unwrap();
    assert_eq!(config.application_name(), Some(name.as_str()));
}
