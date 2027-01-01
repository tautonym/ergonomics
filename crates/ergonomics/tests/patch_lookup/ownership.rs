//! Lookup owns temporary inputs and drops partial output on ordinary failure.

use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn parse_failure_drops_partial_values_and_raw_inputs_without_touching_an_owner() {
    static PARSED_DROPS: AtomicUsize = AtomicUsize::new(0);
    static RAW_DROPS: AtomicUsize = AtomicUsize::new(0);

    struct Parsed(String);

    impl Drop for Parsed {
        fn drop(&mut self) {
            PARSED_DROPS.fetch_add(1, Ordering::SeqCst);
        }
    }

    struct Raw;

    impl AsRef<str> for Raw {
        fn as_ref(&self) -> &str {
            "input"
        }
    }

    impl Drop for Raw {
        fn drop(&mut self) {
            RAW_DROPS.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn parse(key: &'static str, text: &str) -> Result<Parsed, &'static str> {
        if key == "second" {
            Err("second failed")
        } else {
            Ok(Parsed(text.to_owned()))
        }
    }

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = &'static str))]
    struct Values {
        #[patch(key = "first", parse = parse)]
        first: Parsed,
        #[patch(key = "second", parse = parse)]
        second: Parsed,
    }

    let owner = Values {
        first: Parsed(String::from("original first")),
        second: Parsed(String::from("original second")),
    };
    let allocation = owner.first.0.as_ptr();
    let error = ValuesPatch::try_from_lookup(|_| Ok(Some(Raw)))
        .err()
        .unwrap();
    assert_eq!(error, "second failed");
    assert_eq!(PARSED_DROPS.load(Ordering::SeqCst), 1);
    assert_eq!(RAW_DROPS.load(Ordering::SeqCst), 2);
    assert_eq!(owner.first.0.as_ptr(), allocation);
    assert_eq!(owner.second.0, "original second");
    drop(owner);
    assert_eq!(PARSED_DROPS.load(Ordering::SeqCst), 3);
}

#[test]
fn lookup_failure_drops_prior_staged_output_without_looking_up_remaining_keys() {
    static DROPS: AtomicUsize = AtomicUsize::new(0);

    struct Value;

    impl Drop for Value {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn parse(_: &'static str, text: &str) -> Result<Value, u8> {
        if text.is_empty() {
            Err(1)
        } else {
            Ok(Value)
        }
    }

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = u8))]
    struct Values {
        #[patch(key = "first", parse = parse)]
        first: Value,
        #[patch(key = "second", parse = parse)]
        second: Value,
    }

    let result = ValuesPatch::try_from_lookup(|key| {
        if key == "second" {
            Err(17)
        } else {
            Ok(Some("value"))
        }
    });
    assert_eq!(result.err(), Some(17));
    assert_eq!(DROPS.load(Ordering::SeqCst), 1);
    let owner = ValuesPatch::new().apply(Values {
        first: Value,
        second: Value,
    });
    drop(owner.first);
    drop(owner.second);
    assert_eq!(DROPS.load(Ordering::SeqCst), 3);
}

#[test]
fn parser_panics_unwind_temporary_and_staged_values_normally() {
    static DROPS: AtomicUsize = AtomicUsize::new(0);

    struct Value;

    impl Drop for Value {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn parse(key: &'static str, _: &str) -> Result<Value, ()> {
        if key == "panic" {
            panic!("authored parser panic");
        }
        Ok(Value)
    }

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = ()))]
    struct Values {
        #[patch(key = "first", parse = parse)]
        first: Value,
        #[patch(key = "panic", parse = parse)]
        second: Value,
    }

    let result = std::panic::catch_unwind(|| ValuesPatch::try_from_lookup(|_| Ok(Some("value"))));
    assert!(result.is_err());
    assert_eq!(DROPS.load(Ordering::SeqCst), 1);
    let owner = ValuesPatch::new().apply(Values {
        first: Value,
        second: Value,
    });
    drop(owner.first);
    drop(owner.second);
}

#[test]
fn missing_keys_drop_no_parsed_values_and_call_no_parser() {
    static CALLS: AtomicUsize = AtomicUsize::new(0);

    fn parse(_: &'static str, _: &str) -> Result<String, ()> {
        CALLS.fetch_add(1, Ordering::SeqCst);
        Err(())
    }

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = ()))]
    struct Value {
        #[patch(key = "value", parse = parse)]
        value: String,
    }

    let patch = ValuePatch::try_from_lookup(|_| Ok(None::<String>)).unwrap();
    assert!(patch.is_empty());
    assert_eq!(CALLS.load(Ordering::SeqCst), 0);
    let value = String::from("original");
    let allocation = value.as_ptr();
    let updated = patch.apply(Value { value });
    assert_eq!(updated.value.as_ptr(), allocation);
}
