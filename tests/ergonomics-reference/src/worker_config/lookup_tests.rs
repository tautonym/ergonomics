use super::{environment_value, ConfigReadError, VarError};

#[test]
fn environment_adapter_preserves_owned_values_and_missing_keys() {
    let value = String::from("billing");
    let allocation = value.as_ptr();
    let read = environment_value("WORKER_NAME", Ok(value))
        .unwrap()
        .unwrap();
    assert_eq!(read.as_ptr(), allocation);
    assert_eq!(read, "billing");
    assert_eq!(
        environment_value("WORKER_NAME", Err(VarError::NotPresent)),
        Ok(None),
    );
}

#[test]
fn environment_adapter_discards_unreadable_raw_values() {
    let raw = "private-configuration-value";
    let error =
        environment_value("WORKER_NAME", Err(VarError::NotUnicode(raw.into()))).unwrap_err();
    assert_eq!(error, ConfigReadError::NonUnicode { key: "WORKER_NAME" });
    assert!(error.to_string().contains("WORKER_NAME"));
    assert!(!error.to_string().contains(raw));
    assert!(!format!("{error:?}").contains(raw));
}
