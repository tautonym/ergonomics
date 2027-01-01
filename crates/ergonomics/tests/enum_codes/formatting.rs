use core::fmt::Write;

#[derive(ergonomics::EnumCode)]
#[code(display)]
pub enum Label {
    #[code("café東京", alias = "local")]
    International,
    #[code("ready")]
    Ready,
}

#[test]
fn display_uses_canonical_text_for_a_parsed_alias() {
    let value = Label::parse_code("local").unwrap();
    assert_eq!(value.to_string(), "café東京");
    assert_eq!(Label::CODES, ["café東京", "ready"]);
}

#[test]
fn display_width_alignment_and_precision_follow_string_formatting() {
    let value = Label::International;
    assert_eq!(format!("{value:>10.4}"), "      café");
    assert_eq!(format!("{value:*^10.5}"), format!("{:*^10.5}", "café東京"));
    assert_eq!(format!("{value:<8.2}"), "ca      ");
    assert_eq!(format!("{value:.0}"), "");
    assert_eq!(format!("{value:08}"), format!("{:08}", "café東京"));
}

#[test]
fn display_precision_does_not_split_a_multibyte_character() {
    let value = Label::International;
    assert_eq!(format!("{value:.4}"), "café");
    assert_eq!(format!("{value:.5}"), "café東");
    assert_eq!(format!("{value:.6}"), "café東京");
}

struct RejectingWriter {
    writes: usize,
}

impl core::fmt::Write for RejectingWriter {
    fn write_str(&mut self, _value: &str) -> core::fmt::Result {
        self.writes += 1;
        Err(core::fmt::Error)
    }
}

#[test]
fn display_propagates_writer_failure_without_replacing_the_error() {
    let mut writer = RejectingWriter { writes: 0 };
    assert!(write!(&mut writer, "{}", Label::Ready).is_err());
    assert_eq!(writer.writes, 1);
    let mut padded = RejectingWriter { writes: 0 };
    assert!(write!(&mut padded, "{:>10}", Label::Ready).is_err());
    assert_eq!(padded.writes, 1);
}
