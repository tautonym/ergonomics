//! Validation scenarios.

use super::*;

#[test]
fn dns_and_ip_inputs_keep_their_canonical_representation() {
    for (input, expected) in [
        ("RaFt.ExAmPlE", "raft.example"),
        ("a", "a"),
        ("A-1.B-2", "a-1.b-2"),
        ("123", "123"),
        ("127.0.0.1", "127.0.0.1"),
        ("2001:0DB8:0000:0000:0000:0000:0000:0001", "2001:db8::1"),
        ("0:0:0:0:0:0:0:1", "::1"),
        ("::", "::"),
        ("xn--bcher-kva.example", "xn--bcher-kva.example"),
    ] {
        assert_eq!(compare(input), Outcome::Name(expected.to_owned()));
    }
}

#[test]
fn names_that_are_not_ip_addresses_still_follow_the_dns_policy() {
    // These spellings are legal DNS labels upstream. Generation must not
    // silently add a stricter IP-address-only interpretation.
    for input in ["999.999.999.999", "01.002.3.004", "1-2.3-4", "0"] {
        assert_eq!(compare(input), Outcome::Name(input.to_owned()));
    }
}

#[test]
fn all_eight_error_variants_keep_their_fields_and_messages() {
    let cases = [
        ("", "Empty", "TLS server name must not be empty"),
        (
            "a.é",
            "NonAscii { byte_index: 2 }",
            "TLS DNS server name contains non-ASCII data at byte 2",
        ),
        (
            "raft.example.",
            "TrailingDot",
            "TLS DNS server name must not have a trailing dot",
        ),
        (
            "raft..example",
            "EmptyLabel { label_index: 1 }",
            "TLS DNS server name label 1 is empty",
        ),
        (
            "raft.-example",
            "HyphenBoundary { label_index: 1 }",
            "TLS DNS server name label 1 begins or ends with a hyphen",
        ),
        (
            "raft.ex_ample",
            "InvalidLabelByte { label_index: 1, byte_index: 2, byte: 95 }",
            "TLS DNS server name label 1 has invalid byte 0x5f at offset 2",
        ),
    ];
    for (input, details, message) in cases {
        assert_eq!(compare(input), rejected(details, message), "{input:?}");
    }

    assert_eq!(
        compare(&"a".repeat(254)),
        rejected(
            "TooLong { len: 254, maximum: 253 }",
            "TLS server name is 254 bytes, exceeding maximum 253",
        )
    );
    assert_eq!(
        compare(&format!("raft.{}", "a".repeat(64))),
        rejected(
            "LabelTooLong { label_index: 1, len: 64 }",
            "TLS DNS server name label 1 is 64 bytes, exceeding 63",
        )
    );
}

#[test]
fn label_and_total_byte_limits_keep_their_exact_boundaries() {
    assert_eq!(original::MAX_TLS_SERVER_NAME_BYTES, 253);
    assert_eq!(adapted::MAX_TLS_SERVER_NAME_BYTES, 253);
    let label = "A".repeat(63);
    assert_eq!(compare(&label), Outcome::Name("a".repeat(63)));

    let maximum = format!("{label}.{label}.{label}.{}", "B".repeat(61));
    assert_eq!(maximum.len(), 253);
    assert_eq!(
        compare(&maximum),
        Outcome::Name(maximum.to_ascii_lowercase())
    );
    assert_eq!(
        compare(&format!("{maximum}c")),
        rejected(
            "TooLong { len: 254, maximum: 253 }",
            "TLS server name is 254 bytes, exceeding maximum 253",
        )
    );
}

#[test]
fn validation_precedence_is_preserved_when_several_rules_fail() {
    let cases = [
        (
            format!("{}.", "é".repeat(127)),
            "TooLong { len: 255, maximum: 253 }",
            "TLS server name is 255 bytes, exceeding maximum 253",
        ),
        (
            "é.".to_owned(),
            "TrailingDot",
            "TLS DNS server name must not have a trailing dot",
        ),
        (
            ".é".to_owned(),
            "NonAscii { byte_index: 1 }",
            "TLS DNS server name contains non-ASCII data at byte 1",
        ),
        (
            ".bad_".to_owned(),
            "EmptyLabel { label_index: 0 }",
            "TLS DNS server name label 0 is empty",
        ),
        (
            format!("-{}", "_".repeat(63)),
            "LabelTooLong { label_index: 0, len: 64 }",
            "TLS DNS server name label 0 is 64 bytes, exceeding 63",
        ),
        (
            "bad_-".to_owned(),
            "HyphenBoundary { label_index: 0 }",
            "TLS DNS server name label 0 begins or ends with a hyphen",
        ),
    ];
    for (input, details, message) in cases {
        assert_eq!(compare(&input), rejected(details, message), "{input:?}");
    }
}

#[test]
fn invalid_ascii_and_unicode_offsets_remain_byte_offsets() {
    for (input, details, message) in [
        (
            "ab.cd\0ef",
            "InvalidLabelByte { label_index: 1, byte_index: 2, byte: 0 }",
            "TLS DNS server name label 1 has invalid byte 0x00 at offset 2",
        ),
        (
            "ab.cd\tef",
            "InvalidLabelByte { label_index: 1, byte_index: 2, byte: 9 }",
            "TLS DNS server name label 1 has invalid byte 0x09 at offset 2",
        ),
        (
            "ab.🦀é",
            "NonAscii { byte_index: 3 }",
            "TLS DNS server name contains non-ASCII data at byte 3",
        ),
        (
            "ab.[::1]",
            "InvalidLabelByte { label_index: 1, byte_index: 0, byte: 91 }",
            "TLS DNS server name label 1 has invalid byte 0x5b at offset 0",
        ),
    ] {
        assert_eq!(compare(input), rejected(details, message));
    }
}

#[test]
fn caller_whitespace_brackets_and_trailing_dots_are_not_repaired() {
    for input in [" raft.example", "raft.example ", "[::1]", "raft.example."] {
        assert!(matches!(compare(input), Outcome::Rejected { .. }));
    }
}

#[test]
fn the_deterministic_corpus_runs_through_both_construction_routes() {
    // Every ASCII byte appears at the start, middle, and end of a label.
    // Boundary combinations also exercise label and total lengths without a
    // networking dependency, random seed, or duplicated validator.
    let mut scenarios = 0;
    for byte in 0_u8..=127 {
        for input in [
            format!("{}.example", char::from(byte)),
            format!("ab{}cd.example", char::from(byte)),
            format!("example.ab{}", char::from(byte)),
        ] {
            compare(&input);
            scenarios += 1;
        }
    }
    for length in [0, 1, 62, 63, 64, 252, 253, 254] {
        let label = "A".repeat(length);
        for input in [
            label.clone(),
            format!("{label}.example"),
            format!("example.{label}"),
            format!("{label}."),
            format!("-{label}"),
        ] {
            compare(&input);
            scenarios += 1;
        }
    }
    for input in ["é", "e\u{301}", "日本.example", "\u{feff}example", "💡."] {
        compare(input);
        scenarios += 1;
    }
    assert_eq!(scenarios, 429);
}
