#![deny(warnings)]
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::fmt;

use ergonomics_reference::secret::Secret;

struct Credential(String);

#[test]
fn unformatted_values_are_available_only_through_explicit_access() {
    let secret = Secret::new(Credential("CANARY-credential".into()));
    assert_eq!(format!("{secret:?}"), "Secret(\"[redacted]\")");
    assert!(!format!("{secret:#?}").contains("CANARY"));
    assert_eq!(secret.expose().0, "CANARY-credential");
    assert_eq!(secret.into_inner().0, "CANARY-credential");
}

#[test]
fn unsized_inner_values_need_no_debug_implementation() {
    let owned = Secret::new([Credential("first".into()), Credential("second".into())]);
    let view: &Secret<[Credential]> = &owned;
    assert_eq!(format!("{view:?}"), "Secret(\"[redacted]\")");
    assert_eq!(view.expose().len(), 2);
}

struct Sentinel<'a>(&'a Cell<usize>);

impl fmt::Debug for Sentinel<'_> {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        panic!("secret formatter must not run");
    }
}

impl Drop for Sentinel<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

#[test]
fn formatting_neither_formats_nor_drops_the_inner_value() {
    let drops = Cell::new(0);
    let secret = Secret::new(Sentinel(&drops));
    assert!(format!("{secret:?}").contains("[redacted]"));
    assert!(format!("{secret:#?}").contains("[redacted]"));
    assert_eq!(drops.get(), 0);
    let inner = secret.into_inner();
    assert_eq!(drops.get(), 0);
    drop(inner);
    assert_eq!(drops.get(), 1);
}
