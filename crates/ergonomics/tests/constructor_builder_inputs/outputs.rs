struct Recover<T>(T);

#[ergonomics::builder]
impl<T> Recover<T> {
    #[builder]
    fn new(candidate: impl Into<T>, accept: impl FnOnce(&T) -> bool) -> Result<Self, T> {
        let value = candidate.into();
        if accept(&value) {
            Ok(Self(value))
        } else {
            Err(value)
        }
    }
}

#[test]
fn rejected_constructor_candidates_keep_their_owned_allocation() {
    let value = Box::new(String::from("candidate"));
    let pointer = std::ptr::from_ref(value.as_ref());
    let rejected = Recover::<Box<String>>::builder()
        .candidate(value)
        .accept(|value| value.is_empty())
        .build()
        .err()
        .unwrap();
    assert_eq!(std::ptr::from_ref(rejected.as_ref()), pointer);
    let accepted = Recover::<String>::builder()
        .candidate("accepted")
        .accept(|value| !value.is_empty())
        .build()
        .unwrap();
    assert_eq!(accepted.0, "accepted");
}

struct Opaque(usize);

#[ergonomics::builder]
impl Opaque {
    #[builder]
    fn new(value: impl Into<usize>, valid: bool) -> Result<Self, impl std::fmt::Display> {
        let value = value.into();
        if valid {
            Ok(Self(value))
        } else {
            Err(format!("rejected {value}"))
        }
    }
}

#[test]
fn opaque_errors_keep_the_authored_success_and_failure_behavior() {
    let accepted = Opaque::builder()
        .value(4_u8)
        .valid(true)
        .build()
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(accepted.0, 4);
    let rejected = Opaque::builder()
        .value(9_u8)
        .valid(false)
        .build()
        .err()
        .unwrap();
    assert_eq!(rejected.to_string(), "rejected 9");
}

enum Choice {
    Named(String),
}

#[ergonomics::builder]
impl Choice {
    #[builder]
    fn named(value: impl Into<String>) -> Self {
        Self::Named(value.into())
    }
}

#[test]
fn enum_owners_keep_representation_inside_the_constructor() {
    let Choice::Named(value) = Choice::builder().value("named").build();
    assert_eq!(value, "named");
}
