//! Parsing and complete-record acceptance are distinct owned boundaries.

use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn checked_application_validates_once_and_retains_rejected_allocations() {
    static CHECKS: AtomicUsize = AtomicUsize::new(0);

    #[derive(Debug, PartialEq, Eq)]
    enum ParseError {
        Number,
        Name,
    }

    #[derive(Debug, PartialEq, Eq)]
    struct ValidationError;

    fn number(_: &'static str, text: &str) -> Result<usize, ParseError> {
        text.parse().map_err(|_| ParseError::Number)
    }

    fn name(_: &'static str, text: &str) -> Result<String, ParseError> {
        if text.is_empty() {
            Err(ParseError::Name)
        } else {
            Ok(text.to_owned())
        }
    }

    #[derive(ergonomics::Patch, ergonomics::Validate)]
    #[patch(lookup(error = ParseError), validate = Self::validate, error = ValidationError)]
    #[validate(error = ValidationError, check(Self::consistent))]
    struct Config {
        #[patch(key = "name", parse = name)]
        name: String,
        #[patch(key = "batch", parse = number)]
        batch: usize,
        #[patch]
        capacity: usize,
    }

    impl Config {
        fn consistent(&self) -> Result<(), ValidationError> {
            CHECKS.fetch_add(1, Ordering::SeqCst);
            if self.batch > self.capacity {
                Err(ValidationError)
            } else {
                Ok(())
            }
        }
    }

    let patch = ConfigPatch::try_from_lookup(|key| {
        Ok(Some(if key == "name" { "replacement" } else { "12" }))
    })
    .unwrap();
    assert_eq!(CHECKS.load(Ordering::SeqCst), 0);
    let original = Config {
        name: String::from("original"),
        batch: 2,
        capacity: 8,
    };
    let allocation = original.name.as_ptr();
    let rejected = patch.try_apply(original).err().unwrap();
    assert_eq!(CHECKS.load(Ordering::SeqCst), 1);
    assert_eq!(rejected.original().name.as_ptr(), allocation);
    assert_eq!(rejected.error(), &ValidationError);
    let (original, patch, _) = rejected.into_parts();
    let updated = patch.capacity(16).try_apply(original).ok().unwrap();
    assert_eq!(CHECKS.load(Ordering::SeqCst), 2);
    assert_eq!(updated.name, "replacement");
    assert_eq!((updated.batch, updated.capacity), (12, 16));
}

#[test]
fn reading_never_uses_the_owner_default_or_setter_conversion() {
    static CONVERSIONS: AtomicUsize = AtomicUsize::new(0);

    struct Count(usize);

    impl From<usize> for Count {
        fn from(value: usize) -> Self {
            CONVERSIONS.fetch_add(1, Ordering::SeqCst);
            Self(value)
        }
    }

    fn count(_: &'static str, text: &str) -> Result<Count, ()> {
        text.parse().map(Count).map_err(|_| ())
    }

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = ()))]
    struct Config {
        #[patch(into, key = "count", parse = count)]
        count: Count,
    }

    impl Default for Config {
        fn default() -> Self {
            panic!("lookup must not request owner defaults")
        }
    }

    let patch = ConfigPatch::try_from_lookup(|_| Ok(Some("7"))).unwrap();
    assert_eq!(CONVERSIONS.load(Ordering::SeqCst), 0);
    let updated = patch.apply(Config { count: Count(3) });
    assert_eq!(updated.count.0, 7);
    let explicit = ConfigPatch::new().count(11usize).apply(updated);
    assert_eq!(explicit.count.0, 11);
    assert_eq!(CONVERSIONS.load(Ordering::SeqCst), 1);
}

#[test]
fn manual_fields_are_not_read_and_can_complete_a_parsed_patch() {
    fn parse(_: &'static str, text: &str) -> Result<u8, ()> {
        text.parse().map_err(|_| ())
    }

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = ()))]
    struct Config {
        #[patch(key = "value", parse = parse)]
        value: u8,
        #[patch(into)]
        manual: String,
    }

    let mut keys = Vec::new();
    let patch = ConfigPatch::try_from_lookup(|key| {
        keys.push(key);
        Ok(Some("9"))
    })
    .unwrap();
    let updated = patch.manual("authored").apply(Config {
        value: 1,
        manual: String::from("old"),
    });
    assert_eq!(keys, ["value"]);
    assert_eq!(updated.value, 9);
    assert_eq!(updated.manual, "authored");
}
