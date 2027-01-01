pub struct Opaque;

#[derive(ergonomics::Debug)]
struct Config {
    #[debug(skip)]
    token: String,
}

#[test]
fn formerly_rejected_skip_declaration_is_now_a_positive_case() {
    let value = Config {
        token: "PRIVATE".into(),
    };
    assert_eq!(format!("{value:?}"), "Config { .. }");
    assert_eq!(value.token, "PRIVATE");
}

#[derive(ergonomics::Debug)]
#[debug(explicit)]
pub struct Mixed<T> {
    #[debug(skip)]
    pub cache: T,
    #[debug(show)]
    pub visible: u8,
    #[debug(redact)]
    pub secret: T,
    #[debug(summary = Vec::len)]
    pub retained: Vec<T>,
}

#[test]
fn named_fields_keep_declared_labels_with_an_omission_marker() {
    let value = Mixed {
        cache: Opaque,
        visible: 7,
        secret: Opaque,
        retained: vec![Opaque, Opaque],
    };
    assert_eq!(
        format!("{value:?}"),
        "Mixed { visible: 7, secret: \"[redacted]\", retained: 2, .. }"
    );
    assert_eq!(value.visible, 7);
    assert_eq!(value.retained.len(), 2);
    let Mixed { cache, secret, .. } = value;
    let _: (Opaque, Opaque) = (cache, secret);
}

#[derive(ergonomics::Debug)]
pub struct Hidden<T> {
    #[debug(skip)]
    pub first: T,
    #[debug(skip)]
    pub second: T,
}

#[test]
fn all_skipped_named_fields_do_not_require_debug() {
    let value = Hidden {
        first: Opaque,
        second: Opaque,
    };
    assert_eq!(format!("{value:?}"), "Hidden { .. }");
    let _: (Opaque, Opaque) = (value.first, value.second);
}

#[derive(ergonomics::Debug)]
pub struct Tuple<T>(
    pub u8,
    #[debug(skip)] pub T,
    #[debug(summary = Vec::len)] pub Vec<T>,
);

#[derive(ergonomics::Debug)]
pub struct HiddenTuple<T>(#[debug(skip)] pub T);

#[test]
fn tuple_omissions_preserve_the_order_of_remaining_values() {
    let value = Tuple(9, Opaque, vec![Opaque, Opaque]);
    assert_eq!(format!("{value:?}"), "Tuple(9, 2, ..)");
    assert_eq!(value.0, 9);
    let _: Opaque = value.1;
    assert_eq!(value.2.len(), 2);
    let hidden = HiddenTuple(Opaque);
    assert_eq!(format!("{hidden:?}"), "HiddenTuple(..)");
    let _: Opaque = hidden.0;
}

#[derive(ergonomics::Debug)]
#[debug(explicit)]
pub enum Event<T> {
    Named {
        #[debug(skip)]
        state: T,
        #[debug(summary = Vec::len)]
        records: Vec<T>,
    },
    Tuple(#[debug(skip)] T, #[debug(show)] u8),
    Hidden(#[debug(skip)] T),
    Clear(#[debug(summary = Vec::len)] Vec<T>),
    Ready,
}

#[test]
fn each_enum_variant_has_its_own_omission_policy() {
    let named = Event::Named {
        state: Opaque,
        records: vec![Opaque],
    };
    assert_eq!(format!("{named:?}"), "Named { records: 1, .. }");
    if let Event::Named { state, records } = named {
        let _: Opaque = state;
        assert_eq!(records.len(), 1);
    }
    let tuple = Event::Tuple(Opaque, 4);
    assert_eq!(format!("{tuple:?}"), "Tuple(4, ..)");
    if let Event::Tuple(_, visible) = tuple {
        assert_eq!(visible, 4);
    }
    assert_eq!(format!("{:?}", Event::Hidden(Opaque)), "Hidden(..)");
    let clear = Event::Clear(vec![Opaque]);
    assert_eq!(format!("{clear:?}"), "Clear(1)");
    if let Event::Clear(records) = clear {
        assert_eq!(records.len(), 1);
    }
    assert_eq!(format!("{:?}", Event::<Opaque>::Ready), "Ready");
}

#[derive(ergonomics::Debug)]
pub struct r#Record {
    #[debug(skip)]
    pub unused: Opaque,
    #[debug(summary = Vec::len)]
    pub r#match: Vec<Opaque>,
}

#[test]
fn raw_field_and_type_names_keep_their_normal_debug_labels() {
    let value = r#Record {
        unused: Opaque,
        r#match: vec![Opaque],
    };
    assert_eq!(format!("{value:?}"), "Record { match: 1, .. }");
    assert_eq!(value.r#match.len(), 1);
    let _: Opaque = value.unused;
}
