use std::cell::Cell;
use std::rc::Rc;

struct Resource {
    drops: Rc<Cell<usize>>,
    accepted: bool,
}

impl Drop for Resource {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

struct OpaqueError;

fn check(value: &Resource) -> Result<(), OpaqueError> {
    if value.accepted {
        Ok(())
    } else {
        Err(OpaqueError)
    }
}

#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(validate(check), error = OpaqueError)]
#[value(into_inner)]
struct Checked(Resource);

fn resource(accepted: bool) -> (Resource, Rc<Cell<usize>>) {
    let drops = Rc::new(Cell::new(0));
    let value = Resource {
        drops: Rc::clone(&drops),
        accepted,
    };
    (value, drops)
}

#[test]
fn construction_needs_no_debug_clone_default_or_error_traits() {
    let (value, drops) = resource(true);
    let checked = Checked::new(value).ok().unwrap();
    assert_eq!(drops.get(), 0);
    let original = checked.into_inner();
    assert_eq!(drops.get(), 0);
    drop(original);
    assert_eq!(drops.get(), 1);
}

#[test]
fn rejection_moves_opaque_candidate_and_error_without_dropping_candidate() {
    let (value, drops) = resource(false);
    let rejection: CheckedRejection = Checked::new(value).err().unwrap();
    assert!(!rejection.value().accepted);
    let _: &OpaqueError = rejection.error();
    assert_eq!(drops.get(), 0);
    let (original, _error) = rejection.into_parts();
    assert_eq!(drops.get(), 0);
    drop(original);
    assert_eq!(drops.get(), 1);
}

#[test]
fn dropping_unrecovered_rejection_drops_candidate_once() {
    let (value, drops) = resource(false);
    drop(Checked::new(value).err().unwrap());
    assert_eq!(drops.get(), 1);
}

fn lowercase(mut value: String) -> String {
    value.make_ascii_lowercase();
    value
}

fn no_spaces(value: &str) -> Result<(), &'static str> {
    if value.contains(' ') {
        Err("space")
    } else {
        Ok(())
    }
}

#[derive(Debug, ergonomics::Validated, ergonomics::Value)]
#[validated(normalize(lowercase), validate(no_spaces), error = &'static str)]
#[value(into_inner)]
struct Name(String);

#[test]
fn accepted_owned_buffer_keeps_allocation() {
    let input = String::from("IDENTITY");
    let pointer = input.as_ptr();
    let capacity = input.capacity();
    let value = Name::new(input).unwrap().into_inner();
    assert_eq!(value, "identity");
    assert_eq!(value.as_ptr(), pointer);
    assert_eq!(value.capacity(), capacity);
}

#[test]
fn rejected_owned_buffer_keeps_allocation_and_normalized_bytes() {
    let input = String::from("NOT VALID");
    let pointer = input.as_ptr();
    let capacity = input.capacity();
    let rejection = Name::new(input).unwrap_err();
    assert_eq!(rejection.value(), "not valid");
    assert_eq!(rejection.value().as_ptr(), pointer);
    let (mut input, error) = rejection.into_parts();
    assert_eq!(input.as_ptr(), pointer);
    assert_eq!(input.capacity(), capacity);
    assert_eq!(error, "space");
    input.retain(|character| character != ' ');
    assert_eq!(Name::new(input).unwrap().into_inner(), "notvalid");
}

#[derive(ergonomics::Validated)]
#[validated(validate(Self::check), error = ())]
struct DropOwner(Resource);

impl DropOwner {
    fn check(value: &Resource) -> Result<(), ()> {
        if value.accepted {
            Ok(())
        } else {
            Err(())
        }
    }
}

impl Drop for DropOwner {
    fn drop(&mut self) {
        self.0.drops.set(self.0.drops.get() + 10);
    }
}

#[test]
fn owner_is_built_only_after_all_checks_succeed() {
    let (input, drops) = resource(false);
    let rejection = DropOwner::new(input).err().unwrap();
    assert_eq!(drops.get(), 0);
    drop(rejection);
    assert_eq!(drops.get(), 1);

    let (input, drops) = resource(true);
    let owner = DropOwner::new(input).unwrap();
    assert_eq!(drops.get(), 0);
    drop(owner);
    assert_eq!(drops.get(), 11);
}

fn panic_check(_: &Resource) -> Result<(), ()> {
    panic!("authored validation panic")
}

#[derive(ergonomics::Validated)]
#[validated(validate(panic_check), error = ())]
struct Panicking {
    _resource: Resource,
}

#[test]
fn authored_panic_unwinds_without_fabricating_a_rejection() {
    let (input, drops) = resource(true);
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _result = Panicking::new(input);
    }));
    assert!(outcome.is_err());
    assert_eq!(drops.get(), 1);
}

fn mutate_then_reject(value: &Cell<u8>) -> Result<(), ()> {
    value.set(value.get() + 1);
    Err(())
}

#[derive(ergonomics::Validated)]
#[validated(validate(mutate_then_reject), error = ())]
struct Interior {
    _value: Cell<u8>,
}

#[test]
fn shared_validator_interior_mutation_is_retained_in_rejected_candidate() {
    let rejection = Interior::new(Cell::new(4)).err().unwrap();
    assert_eq!(rejection.value().get(), 5);
    let (candidate, ()) = rejection.into_parts();
    assert_eq!(candidate.get(), 5);
}
