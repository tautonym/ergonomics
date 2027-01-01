use ergonomics_reference::diagnostic_snapshot::Snapshot;

struct Payload(String);

#[test]
fn non_debug_payloads_have_a_borrowed_metadata_view() {
    let snapshot = Snapshot::new(
        "jobs",
        vec![Payload("private payload".into())],
        "postgres://private-credentials",
    );
    assert_eq!(
        format!("{snapshot:?}"),
        "Snapshot { revision: 0, cache: CacheSummary { name: \"jobs\", entries: 1 }, endpoint: \"[redacted]\", .. }",
    );
    assert_eq!(snapshot.endpoint(), "postgres://private-credentials");
    assert_eq!(snapshot.summary().name, "jobs");
    assert_eq!(snapshot.summary().entries, 1);
    assert_eq!(snapshot.into_entries()[0].0, "private payload");
}

#[test]
fn live_changes_update_metadata_without_exposing_internal_state() {
    let mut snapshot = Snapshot::new("jobs", vec![Payload("first".into())], "private endpoint");
    snapshot.request_refresh();
    snapshot.request_refresh();
    snapshot.insert(Payload("second".into()));

    assert_eq!(snapshot.refresh_requests(), 2);
    assert_eq!(snapshot.summary().entries, 2);
    assert_eq!(
        format!("{snapshot:?}"),
        "Snapshot { revision: 1, cache: CacheSummary { name: \"jobs\", entries: 2 }, endpoint: \"[redacted]\", .. }",
    );
    let entries = snapshot.into_entries();
    assert_eq!(entries[0].0, "first");
    assert_eq!(entries[1].0, "second");
}

#[test]
fn pretty_diagnostics_keep_the_same_disclosure_policy() {
    let snapshot = Snapshot::new(
        "jobs",
        vec![Payload("secret payload".into())],
        "secret endpoint",
    );
    let output = format!("{snapshot:#?}");
    assert!(output.contains("CacheSummary {\n"));
    assert!(output.contains("entries: 1,"));
    assert!(output.contains("endpoint: \"[redacted]\","));
    assert!(output.ends_with("    ..\n}"));
    for hidden in ["secret payload", "secret endpoint", "refresh", "requests"] {
        assert!(!output.contains(hidden));
    }
}
