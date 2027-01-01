use ergonomics_reference::diagnostic_client::{ClientConfig, Trust};
use std::collections::BTreeMap;

fn config(trust: Trust) -> ClientConfig {
    ClientConfig::new(
        "https://private-origin.invalid",
        BTreeMap::from([
            ("authorization".into(), "private-token".into()),
            ("x-tenant".into(), "private-tenant".into()),
        ]),
        trust,
    )
}

#[test]
fn selected_names_and_flattened_flags_match_handwritten_output() {
    let config = config(Trust::CustomRoot(b"private-root".to_vec()));
    assert_eq!(
        format!("{config:?}"),
        "ClientConfig { endpoint: \"[redacted]\", header_names: [\"authorization\", \"x-tenant\"], explicit_trust_root: true, webpki_roots: false, .. }",
    );
    assert_eq!(format!("{config:?}"), format!("{:?}", config.handwritten()));
}

#[test]
fn each_trust_mode_reports_only_its_selected_flags() {
    for (trust, root, webpki) in [
        (Trust::Platform, false, false),
        (Trust::CustomRoot(vec![1, 2, 3]), true, false),
        (Trust::WebPki, false, true),
    ] {
        let config = config(trust);
        let summary = config.trust().summary();
        assert_eq!(summary.explicit_trust_root, root);
        assert_eq!(summary.webpki_roots, webpki);
        let actual = format!("{config:?}");
        assert!(actual.contains(&format!("explicit_trust_root: {root}")));
        assert!(actual.contains(&format!("webpki_roots: {webpki}")));
        assert_eq!(actual, format!("{:?}", config.handwritten()));
    }
}

#[test]
fn pretty_diagnostics_keep_flat_fields_and_redactions() {
    let config = config(Trust::CustomRoot(b"private-root".to_vec()));
    let actual = format!("{config:#?}");
    assert_eq!(actual, format!("{:#?}", config.handwritten()));
    assert!(actual.contains("    explicit_trust_root: true,"));
    assert!(actual.ends_with("    ..\n}"));
    for hidden in [
        "private-origin",
        "private-token",
        "private-tenant",
        "private-root",
        "TrustSummary",
    ] {
        assert!(!actual.contains(hidden));
    }
}

#[test]
fn formatting_preserves_values_for_application_use() {
    let config = config(Trust::CustomRoot(b"private-root".to_vec()));
    let before = format!("{config:?}");
    assert_eq!(config.endpoint(), "https://private-origin.invalid");
    assert_eq!(config.headers()["authorization"], "private-token");
    assert_eq!(config.headers()["x-tenant"], "private-tenant");
    let Trust::CustomRoot(root) = config.trust() else {
        panic!("expected the original custom root");
    };
    assert_eq!(root, b"private-root");
    assert_eq!(before, format!("{config:?}"));
}
