#![forbid(dead_code)]

use core::cell::Cell;
use core::fmt;
use core::ops::Deref;

struct Sensitive<'a>(&'a Cell<[usize; 5]>);

impl Sensitive<'_> {
    fn record(&self, index: usize) {
        let mut counts = self.0.get();
        counts[index] += 1;
        self.0.set(counts);
    }
}

impl fmt::Debug for Sensitive<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.record(0);
        formatter.write_str("private Debug")
    }
}

impl fmt::Display for Sensitive<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.record(1);
        formatter.write_str("private Display")
    }
}

impl Deref for Sensitive<'_> {
    type Target = str;

    fn deref(&self) -> &str {
        self.record(2);
        "private dereference"
    }
}

impl Clone for Sensitive<'_> {
    fn clone(&self) -> Self {
        self.record(3);
        Self(self.0)
    }
}

impl Drop for Sensitive<'_> {
    fn drop(&mut self) {
        self.record(4);
    }
}

#[derive(ergonomics::Debug)]
enum Hidden<T> {
    #[debug(literal = "payload([redacted])")]
    Payload { secret: T },
}

#[test]
fn formatting_leaves_payload_operations_and_ownership_untouched() {
    let effects = Cell::new([0; 5]);
    let value = Hidden::Payload {
        secret: Sensitive(&effects),
    };
    assert_eq!(format!("{value:?}"), "payload([redacted])");
    assert_eq!(format!("{value:#?}"), "payload([redacted])");
    assert_eq!(effects.get(), [0; 5]);
    let Hidden::Payload { secret } = value;
    assert!(core::ptr::eq(secret.0, &effects));
    assert_eq!(effects.get(), [0; 5]);
    drop(secret);
    assert_eq!(effects.get(), [0, 0, 0, 0, 1]);
}

struct Opaque;

#[test]
fn optional_payload_presence_does_not_change_the_literal_or_require_debug() {
    for secret in [Some(Opaque), None] {
        let value = Hidden::Payload { secret };
        assert_eq!(format!("{value:?}"), "payload([redacted])");
        assert_eq!(format!("{value:#?}"), "payload([redacted])");
        let Hidden::Payload { secret } = value;
        assert!(matches!(secret, Some(Opaque) | None));
    }
}
