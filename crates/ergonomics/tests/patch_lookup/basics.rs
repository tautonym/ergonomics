//! Missing keys, exact optional values, and explicit setter composition.

#[derive(ergonomics::Patch)]
#[patch(lookup(error = &'static str))]
struct Options {
    id: String,
    #[patch(key = "worker.batch", parse = number)]
    batch: usize,
    #[patch(into, key = "worker.label", parse = label)]
    label: Option<String>,
    #[patch]
    enabled: bool,
}

fn number(_: &'static str, input: &str) -> Result<usize, &'static str> {
    input.parse().map_err(|_| "number")
}

fn label(_: &'static str, input: &str) -> Result<Option<String>, &'static str> {
    match input {
        "clear" => Ok(None),
        "invalid" => Err("label"),
        input => Ok(Some(input.to_owned())),
    }
}

fn original() -> Options {
    Options {
        id: String::from("identity"),
        batch: 19,
        label: Some(String::from("retained")),
        enabled: false,
    }
}

#[test]
fn borrowed_lookup_reads_only_explicit_keys_and_preserves_unselected_storage() {
    let values = [("worker.batch", "23"), ("worker.label", "primary")];
    let mut keys = Vec::new();
    let patch = OptionsPatch::try_from_lookup(|key| {
        keys.push(key);
        Ok(values
            .iter()
            .find_map(|(name, value)| (*name == key).then_some(*value)))
    })
    .unwrap();
    let original = original();
    let identity = original.id.as_ptr();
    let updated = patch.enabled(true).apply(original);
    assert_eq!(keys, ["worker.batch", "worker.label"]);
    assert_eq!(updated.id.as_ptr(), identity);
    assert_eq!(updated.batch, 23);
    assert_eq!(updated.label.as_deref(), Some("primary"));
    assert!(updated.enabled);
}

#[test]
fn owned_source_strings_can_be_consumed_after_parsing() {
    let patch = OptionsPatch::try_from_lookup(|key| {
        Ok(Some(String::from(if key == "worker.batch" {
            "31"
        } else {
            "owned"
        })))
    })
    .unwrap();
    let updated = patch.apply(original());
    assert_eq!(updated.batch, 31);
    assert_eq!(updated.label.as_deref(), Some("owned"));
}

#[test]
fn missing_keys_produce_an_empty_patch_and_keep_existing_allocations() {
    let patch = OptionsPatch::try_from_lookup(|_| Ok(None::<&str>)).unwrap();
    assert!(patch.is_empty());
    let original = original();
    let allocation = original.label.as_ref().unwrap().as_ptr();
    let updated = patch.apply(original);
    assert_eq!(updated.batch, 19);
    assert_eq!(updated.label.as_ref().unwrap().as_ptr(), allocation);
}

#[test]
fn parsed_none_is_a_change_and_later_setters_still_win() {
    let clear = OptionsPatch::try_from_lookup(|key| Ok((key == "worker.label").then_some("clear")))
        .unwrap();
    assert!(!clear.is_empty());
    assert!(clear.apply(original()).label.is_none());

    let parsed =
        OptionsPatch::try_from_lookup(|key| Ok((key == "worker.label").then_some("parsed")))
            .unwrap();
    let updated = parsed.label("explicit").batch(43).apply(original());
    assert_eq!(updated.label.as_deref(), Some("explicit"));
    assert_eq!(updated.batch, 43);
}

#[test]
fn optional_aliases_receive_the_whole_field_value() {
    type Label = Option<String>;

    #[derive(ergonomics::Patch)]
    #[patch(lookup(error = &'static str))]
    struct Alias {
        #[patch(key = "label", parse = label)]
        value: Label,
    }

    let patch = AliasPatch::try_from_lookup(|_| Ok(Some("clear"))).unwrap();
    let updated = patch.apply(Alias {
        value: Some(String::from("old")),
    });
    assert!(updated.value.is_none());
}
