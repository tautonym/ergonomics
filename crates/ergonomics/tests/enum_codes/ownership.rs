#[derive(ergonomics::EnumCode)]
pub enum NonCopy {
    #[code("ready", alias = "r")]
    Ready,
    #[code("closed")]
    Closed,
}

#[test]
fn borrowed_code_lookup_does_not_consume_a_non_copy_enum() {
    let value = NonCopy::Ready;
    let first = value.as_str();
    let second = value.as_str();
    assert_eq!((first, second), ("ready", "ready"));
    assert!(matches!(value, NonCopy::Ready));
    assert_eq!(NonCopy::parse_code("r").unwrap().as_str(), "ready");
    assert_eq!(NonCopy::CODES, ["ready", "closed"]);
}

fn owned_to_static(value: NonCopy) -> &'static str {
    value.as_str()
}

#[test]
fn returned_code_lifetime_is_independent_of_the_enum_value() {
    let code: &'static str = owned_to_static(NonCopy::Closed);
    assert_eq!(code, "closed");
}

#[test]
fn drop_enums_are_borrowed_without_destruction_and_parsed_normally() {
    use core::sync::atomic::{AtomicUsize, Ordering};

    static DROPS: AtomicUsize = AtomicUsize::new(0);

    #[derive(ergonomics::EnumCode)]
    #[code(display, from_str)]
    enum Dropped {
        #[code("open", alias = "o")]
        Open,
        #[code("closed")]
        Closed,
    }

    impl Drop for Dropped {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::SeqCst);
        }
    }

    let value = Dropped::Open;
    let code: &'static str = value.as_str();
    assert_eq!(value.to_string(), "open");
    assert_eq!(DROPS.load(Ordering::SeqCst), 0);
    assert!(Dropped::parse_code("unknown").is_none());
    assert_eq!(DROPS.load(Ordering::SeqCst), 0);
    drop(value);
    assert_eq!(code, "open");
    assert_eq!(DROPS.load(Ordering::SeqCst), 1);
    let parsed: Dropped = "o".parse().unwrap();
    assert_eq!(parsed.as_str(), "open");
    drop(parsed);
    assert_eq!(DROPS.load(Ordering::SeqCst), 2);
    assert_eq!(Dropped::CODES, ["open", "closed"]);
}
