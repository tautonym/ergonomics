mod configured {
    #[derive(ergonomics::Patch)]
    #[patch(name = Changes)]
    pub struct Settings {
        #[patch(name = r#type)]
        kind: u8,
        #[patch(name = caption, into)]
        label: Option<String>,
        retained: bool,
    }

    pub fn original() -> Settings {
        Settings {
            kind: 1,
            label: Some("old".into()),
            retained: true,
        }
    }

    pub fn inspect(value: &Settings) -> (u8, Option<&str>, bool) {
        (value.kind, value.label.as_deref(), value.retained)
    }
}

#[test]
fn explicit_patch_and_method_names_are_available_across_the_module_boundary() {
    let patch = configured::Changes::new().r#type(2).caption("new");
    let value = patch.apply(configured::original());
    assert_eq!(configured::inspect(&value), (2, Some("new"), true));
    let value = configured::Changes::new().clear_caption().apply(value);
    assert_eq!(configured::inspect(&value), (2, None, true));
    let value = configured::Changes::new()
        .maybe_caption(Some("exact".into()))
        .apply(value);
    assert_eq!(configured::inspect(&value), (2, Some("exact"), true));
}

#[derive(ergonomics::Patch)]
struct Raw {
    #[patch]
    r#type: u8,
    #[patch]
    r#match: Option<u8>,
}

#[test]
fn raw_field_names_work_with_primary_and_optional_method_names() {
    let value = RawPatch::new().r#type(3).r#match(4).apply(Raw {
        r#type: 1,
        r#match: None,
    });
    assert_eq!((value.r#type, value.r#match), (3, Some(4)));
    let value = RawPatch::new().clear_match().maybe_match(None).apply(value);
    assert_eq!((value.r#type, value.r#match), (3, None));
}

mod generic_names {
    #![allow(non_upper_case_globals)]

    #[derive(ergonomics::Patch)]
    pub struct Names<__ErgonomicsError, const value: usize, const owner: usize> {
        #[patch]
        pub payload: __ErgonomicsError,
        #[patch]
        pub first: [u8; value],
        #[patch]
        pub second: [u8; owner],
    }
}

#[test]
fn generated_names_do_not_shadow_user_type_or_const_parameters() {
    let patch = generic_names::NamesPatch::<String, 2, 3>::new()
        .payload("new".into())
        .first([1, 2])
        .second([3, 4, 5]);
    let updated = patch.apply(generic_names::Names {
        payload: "old".into(),
        first: [0; 2],
        second: [0; 3],
    });
    assert_eq!(updated.payload, "new");
    assert_eq!(updated.first, [1, 2]);
    assert_eq!(updated.second, [3, 4, 5]);
}

#[derive(ergonomics::Builder, ergonomics::With, ergonomics::Patch)]
struct Composed {
    #[builder(into)]
    #[patch(into)]
    name: String,
    #[builder(default = 1)]
    #[with]
    #[patch]
    attempts: u8,
}

#[test]
fn builder_with_and_patch_compose_without_changing_each_others_contracts() {
    let value = Composed::builder().name("created").build().with_attempts(2);
    let value = ComposedPatch::new()
        .name("patched")
        .attempts(3)
        .apply(value);
    assert_eq!(value.name, "patched");
    assert_eq!(value.attempts, 3);
}
