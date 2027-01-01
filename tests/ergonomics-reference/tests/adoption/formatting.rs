//! Formatting scenarios.

use super::*;

fn format_flags(value: impl Display) -> [String; 5] {
    [
        format!("{value}"),
        format!("{value:>30}"),
        format!("{value:.3}"),
        format!("{value:*^30.4}"),
        format!("{value:+#030}"),
    ]
}

#[test]
fn display_keeps_the_upstream_policy_of_ignoring_outer_format_flags() {
    let before = original::TlsServerName::new("RaFt.Example").unwrap();
    let after = adapted::TlsServerName::new("RaFt.Example").unwrap();
    let expected = std::array::from_fn(|_| String::from("raft.example"));
    assert_eq!(format_flags(before), expected);
    assert_eq!(format_flags(after), expected);
}

#[test]
fn structured_error_display_and_source_keep_the_upstream_contract() {
    let before = original::TlsServerName::new("raft._example").unwrap_err();
    let after = adapted::TlsServerName::new("raft._example").unwrap_err();
    assert_eq!(format_flags(&before), format_flags(&after));
    assert_eq!(before.clone(), before);
    assert_eq!(after.clone(), after);
    assert!(before.source().is_none());
    assert!(after.source().is_none());
    assert!(matches!(
        before,
        original::TlsServerNameError::InvalidLabelByte {
            label_index: 1,
            byte_index: 0,
            byte: b'_',
        }
    ));
    assert!(matches!(
        after,
        adapted::TlsServerNameError::InvalidLabelByte {
            label_index: 1,
            byte_index: 0,
            byte: b'_',
        }
    ));
}

struct RefusingWriter;

impl Write for RefusingWriter {
    fn write_str(&mut self, _text: &str) -> fmt::Result {
        Err(fmt::Error)
    }
}

#[test]
fn formatting_failures_propagate_for_values_and_errors() {
    let before = original::TlsServerName::new("raft.example").unwrap();
    let after = adapted::TlsServerName::new("raft.example").unwrap();
    let original_error = original::TlsServerName::new("bad_").unwrap_err();
    let adapted_error = adapted::TlsServerName::new("bad_").unwrap_err();
    assert!(write!(RefusingWriter, "{before}").is_err());
    assert!(write!(RefusingWriter, "{after}").is_err());
    assert!(write!(RefusingWriter, "{original_error}").is_err());
    assert!(write!(RefusingWriter, "{adapted_error}").is_err());
}
