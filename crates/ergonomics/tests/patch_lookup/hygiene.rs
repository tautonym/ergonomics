//! Explicit trait dispatch, exact keys, and the opted-in method namespace.

use std::cell::Cell;

#[test]
fn source_views_use_as_ref_trait_once_instead_of_an_inherent_method() {
    struct Raw<'a> {
        calls: &'a Cell<usize>,
        value: String,
    }

    impl Raw<'_> {
        fn as_ref(&self) -> &str {
            "inherent"
        }
    }

    impl AsRef<str> for Raw<'_> {
        fn as_ref(&self) -> &str {
            self.calls.set(self.calls.get() + 1);
            &self.value
        }
    }

    fn parse(_: &'static str, text: &str) -> Result<u8, ()> {
        text.parse().map_err(|_| ())
    }

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = ()))]
    struct Value {
        #[patch(key = "value", parse = parse)]
        value: u8,
    }

    let calls = Cell::new(0);
    let raw = Raw {
        calls: &calls,
        value: String::from("13"),
    };
    assert_eq!(raw.as_ref(), "inherent");
    assert_eq!(calls.get(), 0);
    let mut raw = Some(raw);
    let patch = ValuePatch::try_from_lookup(|_| Ok(raw.take())).unwrap();
    assert_eq!(calls.get(), 1);
    assert_eq!(patch.apply(Value { value: 1 }).value, 13);
}

#[test]
fn renamed_setters_do_not_transform_the_exact_decoded_key() {
    fn parse(key: &'static str, text: &str) -> Result<u8, ()> {
        assert_eq!(key, "λ.key\0tail");
        text.parse().map_err(|_| ())
    }

    #[derive(ergonomics::Patch)]
    #[patch(name = Changes, lookup(error = ()))]
    struct RawName {
        #[patch(name = r#gen, key = "λ.\u{6b}ey\0tail", parse = parse)]
        r#type: u8,
    }

    let patch = Changes::try_from_lookup(|key| {
        assert_eq!(key, "λ.key\0tail");
        Ok(Some("7"))
    })
    .unwrap();
    assert_eq!(patch.r#gen(11).apply(RawName { r#type: 1 }).r#type, 11);
}

#[test]
fn the_new_method_name_remains_a_valid_legacy_setter_without_lookup() {
    #[derive(ergonomics::Patch)]
    struct Legacy {
        #[patch]
        try_from_lookup: u8,
    }

    let value = LegacyPatch::new()
        .try_from_lookup(13)
        .apply(Legacy { try_from_lookup: 1 });
    assert_eq!(value.try_from_lookup, 13);
}

mod visible {
    fn parse(_: &'static str, text: &str) -> Result<u8, ()> {
        text.parse().map_err(|_| ())
    }

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = ()))]
    pub(super) struct Value {
        #[patch(key = "value", parse = parse)]
        pub value: u8,
    }
}

#[test]
fn lookup_visibility_matches_the_existing_companion_visibility() {
    let patch = visible::ValuePatch::try_from_lookup(|_| Ok(Some("19"))).unwrap();
    assert_eq!(patch.apply(visible::Value { value: 3 }).value, 19);
}
