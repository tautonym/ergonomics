//! Known keys stage exactly one field; parsed None is an explicit clear.

#[derive(Debug, PartialEq, Eq)]
enum ReadError {
    Number(&'static str),
}

fn number(key: &'static str, text: &str) -> Result<u8, ReadError> {
    text.parse().map_err(|_| ReadError::Number(key))
}

fn label(_: &'static str, text: &str) -> Result<Option<String>, ReadError> {
    if text.is_empty() {
        Ok(None)
    } else {
        Ok(Some(text.to_owned()))
    }
}

#[derive(ergonomics::Patch)]
#[patch(lookup(error = ReadError, pair))]
struct Config {
    #[patch(key = "LIMIT", parse = number)]
    limit: u8,
    #[patch(key = "LABEL", parse = label)]
    label: Option<String>,
    #[patch]
    enabled: bool,
}

fn original() -> Config {
    Config {
        limit: 3,
        label: Some("retained".to_owned()),
        enabled: true,
    }
}

#[test]
fn known_key_stages_only_the_selected_field() {
    let patch = ConfigPatch::try_from_pair("LIMIT", String::from("17"))
        .unwrap()
        .unwrap();
    assert!(!patch.is_empty());
    let updated = patch.apply(original());
    assert_eq!(updated.limit, 17);
    assert_eq!(updated.label.as_deref(), Some("retained"));
    assert!(updated.enabled);
}

#[test]
fn unknown_empty_and_wrong_case_keys_remain_distinct_from_parse_errors() {
    for key in ["unknown", "", "limit", " LIMIT", "enabled"] {
        assert!(ConfigPatch::try_from_pair(key, "invalid")
            .unwrap()
            .is_none());
    }
    assert!(matches!(
        ConfigPatch::try_from_pair("LIMIT", "invalid"),
        Err(ReadError::Number("LIMIT"))
    ));
}

#[test]
fn optional_none_is_a_present_patch_and_clears_the_field() {
    let patch = ConfigPatch::try_from_pair("LABEL", "").unwrap().unwrap();
    assert!(!patch.is_empty());
    let updated = patch.apply(original());
    assert_eq!(updated.label, None);
    assert_eq!(updated.limit, 3);
}

#[test]
fn pair_and_lookup_constructors_share_parsers_and_typed_setters() {
    let direct = ConfigPatch::try_from_pair("LIMIT", "9")
        .unwrap()
        .unwrap()
        .enabled(false)
        .apply(original());
    let lookup = ConfigPatch::try_from_lookup(|key| Ok((key == "LIMIT").then_some("9")))
        .unwrap()
        .enabled(false)
        .apply(original());
    assert_eq!(direct.limit, lookup.limit);
    assert_eq!(direct.label, lookup.label);
    assert_eq!(direct.enabled, lookup.enabled);
}

#[test]
fn checked_application_remains_a_separate_boundary() {
    #[derive(Debug, ergonomics::Patch)]
    #[patch(lookup(error = ReadError, pair), validate = Self::check, error = &'static str)]
    struct Checked {
        #[patch(key = "LIMIT", parse = number)]
        limit: u8,
    }

    impl Checked {
        fn check(&self) -> Result<(), &'static str> {
            if self.limit == 0 {
                Err("zero")
            } else {
                Ok(())
            }
        }
    }

    let patch = CheckedPatch::try_from_pair("LIMIT", "0").unwrap().unwrap();
    let rejected = patch.try_apply(Checked { limit: 8 }).unwrap_err();
    assert_eq!(rejected.original().limit, 8);
    assert_eq!(*rejected.error(), "zero");
    let (owner, patch, _) = rejected.into_parts();
    assert_eq!(patch.limit(12).try_apply(owner).unwrap().limit, 12);
}
