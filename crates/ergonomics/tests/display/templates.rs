use super::TupleLine;
use ergonomics::Display;

#[derive(Display)]
#[display("ready")]
struct Ready;

#[derive(Display)]
#[display("empty tuple")]
struct EmptyTuple();

#[derive(Display)]
#[display("empty record")]
struct EmptyRecord {}

#[derive(Display)]
#[display("{label} ({code})")]
struct NamedLine<'a> {
    label: &'a str,
    code: u16,
}

#[test]
fn explicit_messages_cover_every_struct_shape() {
    assert_eq!(Ready.to_string(), "ready");
    assert_eq!(EmptyTuple().to_string(), "empty tuple");
    assert_eq!(EmptyRecord {}.to_string(), "empty record");
    assert_eq!(TupleLine('A', 12).to_string(), "A:12");
    assert_eq!(
        NamedLine {
            label: "partition",
            code: 7,
        }
        .to_string(),
        "partition (7)"
    );
}

#[derive(Display)]
enum Status<'a> {
    #[display("waiting")]
    Waiting,
    #[display("empty tuple")]
    EmptyTuple(),
    #[display("empty record")]
    EmptyRecord {},
    #[display("received {0}")]
    Received(u64),
    #[display("{topic} partition {partition}")]
    Assigned { topic: &'a str, partition: i32 },
    #[display("{0} of {1}")]
    Progress(u32, u32),
}

#[test]
fn each_enum_variant_has_its_own_message() {
    assert_eq!(Status::Waiting.to_string(), "waiting");
    assert_eq!(Status::EmptyTuple().to_string(), "empty tuple");
    assert_eq!(Status::EmptyRecord {}.to_string(), "empty record");
    assert_eq!(Status::Received(18).to_string(), "received 18");
    assert_eq!(
        Status::Assigned {
            topic: "audit",
            partition: 3,
        }
        .to_string(),
        "audit partition 3"
    );
    assert_eq!(Status::Progress(2, 5).to_string(), "2 of 5");
}

#[derive(Display)]
#[display("{{{name}}} / {name} / {{literal}} / {name:?}")]
struct Repeated<'a> {
    name: &'a str,
}

#[test]
fn repeated_captures_and_literal_braces_keep_rust_formatting() {
    assert_eq!(
        Repeated { name: "worker" }.to_string(),
        "{worker} / worker / {literal} / \"worker\""
    );
}

#[derive(Display)]
#[display("d={byte} dbg={byte:?} bin={byte:#010b} oct={byte:o} hex={byte:04x} HEX={byte:#X} sci={value:e} SCI={value:E}")]
struct NumericFormats {
    byte: u8,
    value: f64,
}

#[test]
fn numeric_trait_selection_matches_direct_rust_formatting() {
    let record = NumericFormats {
        byte: 42,
        value: 1250.5,
    };
    assert_eq!(
        record.to_string(),
        format!(
            "d={byte} dbg={byte:?} bin={byte:#010b} oct={byte:o} hex={byte:04x} HEX={byte:#X} sci={value:e} SCI={value:E}",
            byte = record.byte,
            value = record.value,
        )
    );
}

#[derive(Display)]
#[display("{label:*^12.4}|{value:>10.2}|{code:+06}")]
struct LiteralLayout<'a> {
    label: &'a str,
    value: f64,
    code: i32,
}

#[test]
fn literal_width_precision_fill_alignment_and_sign_are_preserved() {
    let record = LiteralLayout {
        label: "alphabet",
        value: 2.75,
        code: 17,
    };
    assert_eq!(
        record.to_string(),
        format!(
            "{label:*^12.4}|{value:>10.2}|{code:+06}",
            label = record.label,
            value = record.value,
            code = record.code,
        )
    );
}

#[derive(Display)]
#[display("{name:}>5}|{name:{<5}|{name:$^5}")]
struct SymbolFills<'a> {
    name: &'a str,
}

#[test]
fn braces_and_dollar_sign_are_valid_literal_fill_characters() {
    let message = SymbolFills { name: "x" };
    assert_eq!(
        message.to_string(),
        format!("{name:}>5}|{name:{<5}|{name:$^5}", name = message.name),
    );
}

#[derive(Display)]
#[display("{values:x?} / {values:X?} / {values:#?}")]
struct DebugFormats {
    values: Vec<u16>,
}

#[test]
fn debug_hex_and_pretty_debug_require_the_debug_trait() {
    let record = DebugFormats {
        values: vec![10, 255, 4096],
    };
    assert_eq!(
        record.to_string(),
        format!(
            "{values:x?} / {values:X?} / {values:#?}",
            values = record.values,
        )
    );
}
