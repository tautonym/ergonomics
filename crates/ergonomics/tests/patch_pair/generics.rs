//! Relocated owner policy and generated identifiers remain hygienic.

use core::marker::PhantomData;

trait Policy {
    type Error;
}

#[derive(ergonomics::Patch)]
#[patch(name = Change, lookup(pair, error = <Self as Policy>::Error))]
struct Config<'a, T: ?Sized, const N: usize> {
    context: &'a T,
    #[patch(key = "BYTES", parse = Self::bytes::<N>)]
    bytes: [u8; N],
}

impl<T: ?Sized, const N: usize> Policy for Config<'_, T, N> {
    type Error = &'static str;
}

impl<T: ?Sized, const N: usize> Config<'_, T, N> {
    fn bytes<const M: usize>(key: &'static str, text: &str) -> Result<[u8; M], &'static str> {
        text.parse().map(|byte| [byte; M]).map_err(|_| key)
    }
}

#[test]
fn owner_self_and_const_generics_survive_pair_generation() {
    let owner = Config {
        context: "borrowed",
        bytes: [0; 3],
    };
    let patch = Change::<str, 3>::try_from_pair("BYTES", "19")
        .unwrap()
        .unwrap();
    let owner = patch.apply(owner);
    assert_eq!(owner.context, "borrowed");
    assert_eq!(owner.bytes, [19; 3]);
}

#[test]
fn inputs_and_errors_need_no_unrelated_bounds() {
    struct Failure;
    struct Value(u8);

    fn parse(_: &'static str, text: &str) -> Result<Value, Failure> {
        text.parse().map(Value).map_err(|_| Failure)
    }

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = Failure, pair))]
    struct Opaque<__ErgonomicsPairValue> {
        retained: PhantomData<fn() -> __ErgonomicsPairValue>,
        #[patch(key = "VALUE", parse = parse)]
        value: Value,
    }

    let patch = OpaquePatch::<Failure>::try_from_pair("VALUE", "31")
        .ok()
        .unwrap()
        .unwrap();
    let value = patch.apply(Opaque {
        retained: PhantomData,
        value: Value(0),
    });
    assert_eq!(value.value.0, 31);
}

#[test]
fn static_borrowed_results_do_not_borrow_temporary_input() {
    fn parse<'a>(_: &'static str, text: &str) -> Result<&'a str, &'a str> {
        if text == "on" {
            Ok("enabled")
        } else {
            Err("unsupported")
        }
    }

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = &'a str, pair))]
    struct Borrowed<'a> {
        #[patch(key = "STATE", parse = parse)]
        state: &'a str,
    }

    let original = String::from("off");
    let patch = BorrowedPatch::try_from_pair("STATE", String::from("on"))
        .unwrap()
        .unwrap();
    let value = patch.apply(Borrowed { state: &original });
    assert_eq!(value.state, "enabled");
    assert_eq!(original, "off");
}
