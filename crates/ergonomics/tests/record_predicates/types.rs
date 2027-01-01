#[derive(ergonomics::Validate)]
#[validate(error = &'_ str)]
struct Text {
    #[validate(predicate = |value| !value.is_empty(), error = self.message.as_str())]
    value: String,
    message: String,
}

#[test]
fn untyped_closures_receive_the_field_type_before_checking_method_calls() {
    let value = Text {
        value: String::from("present"),
        message: String::from("missing"),
    };
    assert_eq!(value.validate(), Ok(()));
}

#[test]
fn a_lazy_error_can_borrow_the_same_owner() {
    let value = Text {
        value: String::new(),
        message: String::from("same storage"),
    };
    let error = value.validate().unwrap_err();
    assert_eq!(error.as_ptr(), value.message.as_ptr());
}

fn nonempty(value: &str) -> bool {
    !value.is_empty()
}

#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Coerced(#[validate(predicate = nonempty, error = ())] String);

#[test]
fn function_paths_keep_native_borrow_coercions() {
    assert_eq!(Coerced(String::from("value")).validate(), Ok(()));
    assert_eq!(Coerced(String::new()).validate(), Err(()));
}

trait Accepted {
    fn accepted(&self) -> bool;
}

impl Accepted for [u8] {
    fn accepted(&self) -> bool {
        !self.is_empty()
    }
}

impl<const N: usize> Accepted for [u8; N] {
    fn accepted(&self) -> bool {
        N > 0
    }
}

#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Tail<T: Accepted + ?Sized> {
    #[validate(predicate = |value| value.accepted(), error = ())]
    value: T,
}

#[test]
fn an_unsized_field_uses_only_the_owners_authored_bound() {
    let owner = Tail { value: [1, 2, 3] };
    let view: &Tail<[u8]> = &owner;
    assert_eq!(view.validate(), Ok(()));
}

#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Generic<'a, T: Accepted + ?Sized, const N: usize> {
    #[validate(predicate = |value| value.accepted(), error = ())]
    value: &'a T,
    #[validate(predicate = |value| value.len() == N, error = ())]
    bytes: [u8; N],
}

#[test]
fn owner_generics_and_lifetimes_remain_in_scope() {
    let bytes = [1_u8, 2];
    let owner = Generic {
        value: &bytes[..],
        bytes: [0_u8; 3],
    };
    assert_eq!(owner.validate(), Ok(()));
}

#[derive(ergonomics::Validate)]
#[validate(error = &'static str)]
struct OwnerBound {
    maximum: usize,
    #[validate(predicate = |value| *value <= self.maximum, error = Self::failure())]
    requested: usize,
}

impl OwnerBound {
    fn failure() -> &'static str {
        "too large"
    }
}

#[test]
fn predicates_and_errors_keep_explicit_self_and_owner_scope() {
    assert_eq!(
        OwnerBound {
            maximum: 5,
            requested: 4
        }
        .validate(),
        Ok(())
    );
    assert_eq!(
        OwnerBound {
            maximum: 5,
            requested: 6
        }
        .validate(),
        Err("too large")
    );
}

#[derive(ergonomics::Validate)]
#[validate(error = (), name = check, vis = pub(self))]
struct Named(#[validate(error = (), predicate = |value| *value > 0)] u8);

#[test]
fn tuple_fields_and_existing_method_policy_compose_with_predicates() {
    assert_eq!(Named(1).check(), Ok(()));
    assert_eq!(Named(0).check(), Err(()));
}

#[derive(ergonomics::Validate)]
#[validate(error = &'static str)]
struct ErrorExpression {
    recover: bool,
    #[validate(
        predicate = |value| *value > 0,
        error = {
            if self.recover {
                return Ok(());
            }
            Self::failure()?
        },
    )]
    value: u8,
}

impl ErrorExpression {
    fn failure() -> Result<&'static str, &'static str> {
        Err("authored propagation")
    }
}

#[test]
fn authored_control_flow_in_a_lazy_error_keeps_method_scope() {
    assert_eq!(
        ErrorExpression {
            recover: true,
            value: 0
        }
        .validate(),
        Ok(())
    );
    assert_eq!(
        ErrorExpression {
            recover: false,
            value: 0
        }
        .validate(),
        Err("authored propagation"),
    );
    assert_eq!(
        ErrorExpression {
            recover: false,
            value: 1
        }
        .validate(),
        Ok(())
    );
}
