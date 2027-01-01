use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;

type Drops = Rc<RefCell<Vec<&'static str>>>;

struct Token {
    name: &'static str,
    bytes: Vec<u8>,
    drops: Drops,
}

impl Drop for Token {
    fn drop(&mut self) {
        self.drops.borrow_mut().push(self.name);
    }
}

fn token(name: &'static str, drops: &Drops) -> Token {
    Token {
        name,
        bytes: name.as_bytes().to_vec(),
        drops: Rc::clone(drops),
    }
}

#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate, error = ())]
struct Owner {
    #[patch]
    primary: Token,
    #[patch]
    secondary: Option<Token>,
    retained: Token,
    mode: u8,
    drops: Drops,
}

impl Owner {
    fn validate(&self) -> Result<(), ()> {
        match self.mode {
            0 => Ok(()),
            1 => Err(()),
            _ => panic!("validator panic"),
        }
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        self.drops.borrow_mut().push("owner");
    }
}

fn owner(drops: &Drops, mode: u8) -> Owner {
    Owner {
        primary: token("old", drops),
        secondary: Some(token("old_optional", drops)),
        retained: token("retained", drops),
        mode,
        drops: Rc::clone(drops),
    }
}

fn assert_drops(drops: &Drops, expected: &[&'static str]) {
    let mut actual = drops.borrow().clone();
    let mut expected = expected.to_vec();
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
fn success_moves_replacements_and_drops_superseded_values_once() {
    let drops = Drops::default();
    let original = owner(&drops, 0);
    let retained = original.retained.bytes.as_ptr();
    let incoming = token("new", &drops);
    let incoming_address = incoming.bytes.as_ptr();
    let value = OwnerPatch::default()
        .primary(incoming)
        .clear_secondary()
        .try_apply(original)
        .expect("accepted");
    assert_eq!(value.primary.bytes.as_ptr(), incoming_address);
    assert_eq!(value.retained.bytes.as_ptr(), retained);
    assert!(value.secondary.is_none());
    assert_drops(&drops, &["old", "old_optional"]);
    drop(value);
    assert_drops(&drops, &["old", "old_optional", "new", "retained", "owner"]);
}

#[test]
fn rejection_preserves_both_owned_inputs_and_can_retry_without_reallocation() {
    let drops = Drops::default();
    let original = owner(&drops, 1);
    let original_address = original.primary.bytes.as_ptr();
    let retained = original.retained.bytes.as_ptr();
    let incoming = token("new", &drops);
    let incoming_address = incoming.bytes.as_ptr();
    let optional = token("new_optional", &drops);
    let optional_address = optional.bytes.as_ptr();
    let rejected = OwnerPatch::new()
        .primary(incoming)
        .secondary(optional)
        .try_apply(original)
        .err()
        .expect("policy rejects the candidate");
    assert_eq!(rejected.original().primary.bytes.as_ptr(), original_address);
    assert_eq!(rejected.original().retained.bytes.as_ptr(), retained);
    assert_eq!(
        rejected.original().secondary.as_ref().unwrap().name,
        "old_optional"
    );
    assert!(drops.borrow().is_empty());

    let (mut original, patch, ()) = rejected.into_parts();
    original.mode = 0;
    let accepted = patch.try_apply(original).expect("same patch is accepted");
    assert_eq!(accepted.primary.bytes.as_ptr(), incoming_address);
    assert_eq!(
        accepted.secondary.as_ref().unwrap().bytes.as_ptr(),
        optional_address
    );
    assert_eq!(accepted.retained.bytes.as_ptr(), retained);
    assert_drops(&drops, &["old", "old_optional"]);
    drop(accepted);
    assert_drops(
        &drops,
        &[
            "old",
            "old_optional",
            "new",
            "new_optional",
            "retained",
            "owner",
        ],
    );
}

#[test]
fn a_rejected_clear_request_remains_clear_when_retried() {
    let drops = Drops::default();
    let rejected = OwnerPatch::new()
        .clear_secondary()
        .try_apply(owner(&drops, 1))
        .err()
        .expect("rejected clear");
    assert_eq!(
        rejected.original().secondary.as_ref().unwrap().name,
        "old_optional"
    );
    assert!(!rejected.patch().is_empty());
    assert!(drops.borrow().is_empty());
    let (mut original, patch, ()) = rejected.into_parts();
    original.mode = 0;
    let accepted = patch.try_apply(original).expect("retry clear");
    assert!(accepted.secondary.is_none());
    assert_drops(&drops, &["old_optional"]);
    drop(accepted);
    assert_drops(&drops, &["old", "old_optional", "retained", "owner"]);
}

#[test]
fn replacing_or_clearing_a_pending_request_drops_only_that_request() {
    let drops = Drops::default();
    let patch = OwnerPatch::new().primary(token("first", &drops));
    assert!(drops.borrow().is_empty());
    let patch = patch
        .primary(token("second", &drops))
        .secondary(token("pending_optional", &drops))
        .clear_secondary();
    assert_drops(&drops, &["first", "pending_optional"]);
    assert!(!patch.is_empty());
    drop(patch);
    assert_drops(&drops, &["first", "second", "pending_optional"]);
}

#[test]
fn validator_panics_unwind_each_owned_resource_once() {
    let drops = Drops::default();
    let original = owner(&drops, 2);
    let patch = OwnerPatch::new()
        .primary(token("new", &drops))
        .secondary(token("new_optional", &drops));
    let result = catch_unwind(AssertUnwindSafe(|| {
        drop(patch.try_apply(original));
    }));
    assert!(result.is_err());
    assert_drops(
        &drops,
        &[
            "old",
            "old_optional",
            "new",
            "new_optional",
            "retained",
            "owner",
        ],
    );
}
