//! Owner-qualified policy paths retain generic, lifetime, and const scope.

use core::marker::PhantomData;

trait Policy {
    type Failure;
    fn parse(key: &'static str, value: &str) -> Result<u8, Self::Failure>;
}

#[derive(ergonomics::Patch)]
#[patch(name = Changes, lookup(error = <Self as Policy>::Failure))]
struct Generic<'a, T: ?Sized, const N: usize> {
    context: &'a T,
    #[patch(key = "number", parse = <Self as Policy>::parse)]
    number: u8,
    #[patch(key = "bytes", parse = Self::parse_bytes::<N>)]
    bytes: [u8; N],
}

impl<T: ?Sized, const N: usize> Generic<'_, T, N> {
    fn parse_bytes<const M: usize>(_: &'static str, value: &str) -> Result<[u8; M], &'static str> {
        value.parse().map(|value| [value; M]).map_err(|_| "bytes")
    }
}

impl<T: ?Sized, const N: usize> Policy for Generic<'_, T, N> {
    type Failure = &'static str;

    fn parse(key: &'static str, value: &str) -> Result<u8, Self::Failure> {
        assert_eq!(key, "number");
        value.parse().map_err(|_| "number")
    }
}

#[test]
fn owner_self_paths_and_const_generics_survive_companion_relocation() {
    let patch = Changes::<str, 3>::try_from_lookup(|_| Ok(Some("17"))).unwrap();
    let updated = patch.apply(Generic {
        context: "kept",
        number: 1,
        bytes: [2; 3],
    });
    assert_eq!(updated.context, "kept");
    assert_eq!(updated.number, 17);
    assert_eq!(updated.bytes, [17; 3]);
}

#[test]
fn parser_can_return_a_static_reference_without_borrowing_temporary_text() {
    fn parse<'a>(_: &'static str, text: &str) -> Result<&'a str, &'a str> {
        match text {
            "enabled" => Ok("canonical"),
            _ => Err("unsupported"),
        }
    }

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = &'a str))]
    struct Borrowed<'a> {
        #[patch(key = "label", parse = parse)]
        label: &'a str,
    }

    let retained = String::from("original");
    let original = Borrowed { label: &retained };
    let patch = BorrowedPatch::try_from_lookup(|_| Ok(Some(String::from("enabled")))).unwrap();
    let updated = patch.apply(original);
    assert_eq!(updated.label, "canonical");
    assert_eq!(retained, "original");
}

#[test]
fn generic_field_and_error_need_no_clone_default_or_debug() {
    struct Failure<T>(PhantomData<fn() -> T>);

    struct Value(u8);

    impl core::str::FromStr for Value {
        type Err = ();

        fn from_str(text: &str) -> Result<Self, Self::Err> {
            text.parse().map(Value).map_err(|_| ())
        }
    }

    fn parse<T: core::str::FromStr>(_: &'static str, text: &str) -> Result<T, Failure<T>> {
        text.parse().map_err(|_| Failure(PhantomData))
    }

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = Failure<T>))]
    struct Generic<T: core::str::FromStr> {
        #[patch(key = "value", parse = parse::<T>)]
        value: T,
    }

    let patch = GenericPatch::<Value>::try_from_lookup(|_| Ok(Some("29")))
        .ok()
        .unwrap();
    let updated = patch.apply(Generic { value: Value(3) });
    assert_eq!(updated.value.0, 29);
}

#[test]
fn generic_names_used_by_the_owner_do_not_capture_method_parameters() {
    fn parse(_: &'static str, text: &str) -> Result<u8, ()> {
        text.parse().map_err(|_| ())
    }

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = ()))]
    struct Collision<__ErgonomicsLookupValue, __ErgonomicsLookup, __ErgonomicsInput> {
        retained: PhantomData<(
            __ErgonomicsLookupValue,
            __ErgonomicsLookup,
            __ErgonomicsInput,
        )>,
        #[patch(key = "value", parse = parse)]
        value: u8,
    }

    struct Opaque;

    let patch =
        CollisionPatch::<Opaque, Opaque, Opaque>::try_from_lookup(|_| Ok(Some("41"))).unwrap();
    let updated = patch.apply(Collision {
        retained: PhantomData,
        value: 0,
    });
    assert_eq!(updated.value, 41);
}
