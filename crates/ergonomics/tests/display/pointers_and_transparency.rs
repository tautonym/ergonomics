use super::Number;
use ergonomics::Display;

#[derive(Display)]
#[display("{pointer:p}")]
struct RawPointer {
    pointer: *const u8,
}

#[derive(Display)]
#[display("{pointer} / {pointer:p} / {pointer:?}")]
struct BorrowedPointer<'a> {
    pointer: &'a u8,
}

#[derive(Display)]
#[display("{pointer:p}")]
struct MutablePointer<'a> {
    pointer: &'a mut u8,
}

#[derive(Display)]
enum PointerEvent<'a> {
    #[display("{0:p}")]
    Raw(*const u8),
    #[display("{0:p}")]
    Borrowed(&'a u8),
    #[display("{pointer:p}")]
    Owned { pointer: Box<u8> },
}

#[test]
fn pointer_formatting_uses_field_values_not_pattern_binding_addresses() {
    let byte = 7;
    let raw = RawPointer { pointer: &byte };
    assert_eq!(raw.to_string(), format!("{:p}", raw.pointer));
    let borrowed = BorrowedPointer { pointer: &byte };
    assert_eq!(
        borrowed.to_string(),
        format!(
            "{pointer} / {pointer:p} / {pointer:?}",
            pointer = borrowed.pointer,
        ),
    );
    let event = PointerEvent::Raw(&byte);
    assert_eq!(event.to_string(), format!("{:p}", &byte));
    let event = PointerEvent::Borrowed(&byte);
    assert_eq!(event.to_string(), format!("{:p}", &byte));
    let event = PointerEvent::Owned {
        pointer: Box::new(9),
    };
    let PointerEvent::Owned { pointer } = &event else {
        panic!("expected owned pointer");
    };
    assert_eq!(event.to_string(), format!("{:p}", pointer.as_ref()));

    let mut byte = 11;
    let mutable = MutablePointer { pointer: &mut byte };
    assert_eq!(mutable.to_string(), format!("{:p}", mutable.pointer));
}

#[derive(Display)]
#[display(transparent)]
struct Label<'a> {
    text: &'a str,
}

#[test]
fn transparent_structs_forward_the_outer_formatter_flags() {
    let number = Number(23);
    assert_eq!(format!("{number:+08}"), format!("{:+08}", 23u32));
    let label = Label { text: "alphabet" };
    assert_eq!(format!("{label:*^12.4}"), format!("{:*^12.4}", "alphabet"));
}

#[derive(Display)]
enum TransparentVariants<'a> {
    #[display(transparent)]
    Tuple(u32),
    #[display(transparent)]
    Named { text: &'a str },
    #[display("ready")]
    Ready,
}

#[test]
fn transparent_enum_variants_forward_the_outer_formatter_flags() {
    let value = TransparentVariants::Tuple(17);
    assert_eq!(format!("{value:06}"), "000017");
    let value = TransparentVariants::Named { text: "title" };
    assert_eq!(format!("{value:>8.3}"), "     tit");
    assert_eq!(TransparentVariants::Ready.to_string(), "ready");
}
