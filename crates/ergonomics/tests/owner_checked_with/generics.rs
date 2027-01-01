trait Policy<'a> {
    type Error;
    fn check<const MIN: u8>(&self, candidate: &u8) -> Result<(), Self::Error>;
}

#[derive(ergonomics::With)]
struct Envelope<'a, T: ?Sized, const N: usize>
where
    T: 'a,
{
    #[with(validate_with_owner = <Self as Policy<'a>>::check::<2>, error = <Self as Policy<'a>>::Error)]
    value: u8,
    context: &'a T,
    reason: &'a str,
    bytes: [u8; N],
}

impl<'a, T: ?Sized, const N: usize> Policy<'a> for Envelope<'a, T, N> {
    type Error = &'a str;
    fn check<const MIN: u8>(&self, candidate: &u8) -> Result<(), Self::Error> {
        if *candidate >= MIN && *candidate > self.value && usize::from(*candidate) <= N {
            Ok(())
        } else {
            Err(self.reason)
        }
    }
}

#[test]
fn qualified_callbacks_const_arguments_and_generics_add_no_blanket_bounds() {
    struct NoTraits;
    let context = NoTraits;
    let value = Envelope {
        value: 1,
        context: &context,
        reason: "out of range",
        bytes: [7; 4],
    }
    .with_value(3)
    .unwrap();
    assert_eq!(value.value, 3);
    assert!(core::ptr::eq(value.context, &context));
    assert_eq!(value.bytes, [7; 4]);
}

#[test]
fn errors_can_retain_external_owner_data_after_the_owner_is_consumed() {
    let reason = String::from("borrowed rejection");
    let owner = Envelope::<str, 4> {
        value: 1,
        context: "unsized",
        reason: &reason,
        bytes: [7; 4],
    };
    let Err(error) = owner.with_value(0) else {
        panic!("must reject before replacement")
    };
    assert_eq!(error, reason);
    assert_eq!(error.as_ptr(), reason.as_ptr());
}

#[derive(ergonomics::With)]
struct Borrowed<'a> {
    #[with(validate_with_owner = Self::check, error = &'a str)]
    text: &'a str,
    reject: bool,
}

impl<'a> Borrowed<'a> {
    fn check(&self, candidate: &&'a str) -> Result<(), &'a str> {
        if self.reject {
            Err(*candidate)
        } else {
            Ok(())
        }
    }
}

#[test]
fn errors_can_retain_a_candidates_external_referent() {
    let local = String::from("external candidate");
    let Err(error) = (Borrowed {
        text: "old",
        reject: true,
    })
    .with_text(&local) else {
        panic!("configured rejection")
    };
    assert_eq!(error.as_ptr(), local.as_ptr());
    let accepted = Borrowed {
        text: "old",
        reject: false,
    }
    .with_text(&local)
    .unwrap();
    assert_eq!(accepted.text.as_ptr(), local.as_ptr());
}

#[derive(ergonomics::With)]
struct Chain {
    ordinal: u8,
    #[with(some, validate_with_owner = Self::check_next, error = &'static str)]
    next: Option<Box<Self>>,
}

impl Chain {
    fn check_next(&self, next: &Self) -> Result<(), &'static str> {
        if next.ordinal > self.ordinal {
            Ok(())
        } else {
            Err("not ascending")
        }
    }
}

#[test]
fn self_field_types_and_borrow_coercions_keep_the_owner_scope() {
    let owner = Chain {
        ordinal: 2,
        next: None,
    }
    .with_next(Box::new(Chain {
        ordinal: 3,
        next: None,
    }))
    .unwrap();
    assert_eq!(owner.next.as_ref().unwrap().ordinal, 3);
    assert!(matches!(
        owner.with_next(Box::new(Chain {
            ordinal: 1,
            next: None
        })),
        Err("not ascending")
    ));
}

#[derive(ergonomics::With)]
struct Mutable<'a> {
    #[with(validate_with_owner = Self::check, error = ())]
    value: &'a mut u8,
    maximum: u8,
}

impl Mutable<'_> {
    fn check(&self, candidate: &&mut u8) -> Result<(), ()> {
        if **candidate <= self.maximum {
            Ok(())
        } else {
            Err(())
        }
    }
}

#[test]
fn unique_borrow_inputs_move_without_clone_or_copy_requirements() {
    let mut original = 1;
    let mut replacement = 2;
    let owner = Mutable {
        value: &mut original,
        maximum: 4,
    }
    .with_value(&mut replacement)
    .unwrap();
    *owner.value += 1;
    assert_eq!(original, 1);
    assert_eq!(replacement, 3);
}
