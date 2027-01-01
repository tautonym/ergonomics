use core::fmt;
use core::ops::Deref;

pub struct Sensitive;

impl fmt::Debug for Sensitive {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        panic!("redacted values must never be formatted")
    }
}

impl Deref for Sensitive {
    type Target = str;

    fn deref(&self) -> &str {
        panic!("redacted values must never be dereferenced")
    }
}

#[derive(ergonomics::Debug)]
#[debug(explicit)]
pub struct Diagnostic {
    #[debug(show, rename = "connected")]
    pub ready: bool,
    #[debug(rename = "credentials", redact = "<hidden>")]
    pub secret: Sensitive,
    #[debug(summary = Vec::len, rename = "entry_count")]
    pub entries: Vec<Sensitive>,
}

#[test]
fn renaming_combines_with_each_visible_policy() {
    let value = Diagnostic {
        ready: true,
        secret: Sensitive,
        entries: vec![Sensitive, Sensitive],
    };
    assert_eq!(
        format!("{value:?}"),
        "Diagnostic { connected: true, credentials: \"<hidden>\", entry_count: 2 }"
    );
    assert!(value.ready);
    assert_eq!(value.entries.len(), 2);
    let _: Sensitive = value.secret;
}

#[derive(ergonomics::Debug)]
pub struct DefaultPolicy {
    #[debug(rename = "display name")]
    pub name: &'static str,
    #[debug(rename = "")]
    pub r#type: u8,
}

#[test]
fn ordinary_rename_defaults_to_show_and_accepts_literal_labels() {
    let value = DefaultPolicy {
        name: "worker",
        r#type: 7,
    };
    assert_eq!(
        format!("{value:?}"),
        "DefaultPolicy { display name: \"worker\", : 7 }"
    );
    assert_eq!((value.name, value.r#type), ("worker", 7));
}

#[derive(ergonomics::Debug)]
pub enum Phase<T> {
    Ready {
        #[debug(redact, rename = "payload")]
        secret: T,
        #[debug(show, rename = "code")]
        status: u8,
    },
    Waiting {
        #[debug(rename = "code")]
        reason: u8,
    },
}

#[test]
fn renamed_enum_labels_are_local_to_the_active_variant() {
    let ready = Phase::Ready {
        secret: Sensitive,
        status: 3,
    };
    let waiting: Phase<Sensitive> = Phase::Waiting { reason: 9 };
    assert_eq!(
        format!("{ready:?}"),
        "Ready { payload: \"[redacted]\", code: 3 }"
    );
    assert_eq!(format!("{waiting:?}"), "Waiting { code: 9 }");
    if let Phase::Ready { secret, status } = ready {
        let _: Sensitive = secret;
        assert_eq!(status, 3);
    }
    if let Phase::Waiting { reason } = waiting {
        assert_eq!(reason, 9);
    }
}

#[derive(ergonomics::Debug)]
pub struct Tail<T: ?Sized> {
    #[debug(rename = "value")]
    pub data: T,
}

#[test]
fn shown_unsized_tails_keep_the_standard_double_borrow_behavior() {
    let value = Tail { data: [2, 5, 8] };
    let tail: &Tail<[u8]> = &value;
    assert_eq!(format!("{tail:?}"), "Tail { value: [2, 5, 8] }");
    assert_eq!(tail.data.len(), 3);
}

#[derive(ergonomics::Debug)]
pub struct Escaped {
    #[debug(rename = "line\nbreak")]
    pub count: u16,
}

struct Expected(u16);

impl fmt::Debug for Expected {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Escaped")
            .field("line\nbreak", &self.0)
            .finish()
    }
}

#[test]
fn literal_names_and_format_flags_follow_the_standard_debug_builder() {
    let value = Escaped { count: 31 };
    let expected = Expected(value.count);
    assert_eq!(format!("{value:?}"), format!("{expected:?}"));
    assert_eq!(format!("{value:#?}"), format!("{expected:#?}"));
    assert_eq!(format!("{value:x?}"), format!("{expected:x?}"));
    assert_eq!(format!("{value:#X?}"), format!("{expected:#X?}"));
    assert_eq!(format!("{value:20.3?}"), format!("{expected:20.3?}"));
}
