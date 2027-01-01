#[derive(ergonomics::EnumCode, ergonomics::Variants, ergonomics::Default)]
#[code(display, catalog, from_str)]
enum Delivery {
    #[code("queued", alias = "pending")]
    #[variant(is, try_into)]
    #[default]
    Queued,
    #[code("sent")]
    #[variant(is)]
    Sent,
}

#[test]
fn catalogs_compose_with_selected_text_traits_and_variant_operations() {
    let initial = Delivery::default();
    assert_eq!(initial.index(), 0);
    assert!(initial.is_queued());
    assert!(initial.try_into_queued().is_ok());
    let parsed: Delivery = "pending".parse().unwrap();
    assert_eq!(parsed.to_string(), "queued");
    let sent = Delivery::from_index(1).unwrap();
    assert!(sent.is_sent());
    assert_eq!(sent.try_into_queued().err().unwrap().index(), 1);
    assert_eq!(Delivery::COUNT, Delivery::CODES.len());
}

// These spellings deliberately exercise names that the optional catalog owns.
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
#[derive(ergonomics::EnumCode)]
enum ExistingNames {
    #[code("all")]
    ALL,
    #[code("count")]
    COUNT,
    #[code("index")]
    index,
    #[code("from-index")]
    from_index,
}

#[test]
fn omitting_catalog_preserves_variants_named_after_the_new_items() {
    let values = [
        ExistingNames::ALL,
        ExistingNames::COUNT,
        ExistingNames::index,
        ExistingNames::from_index,
    ];
    for (value, code) in values.into_iter().zip(ExistingNames::CODES) {
        assert_eq!(value.as_str(), *code);
        assert_eq!(ExistingNames::parse_code(code).unwrap().as_str(), *code);
    }
}

#[derive(ergonomics::EnumCode)]
enum Authored {
    #[code("ready")]
    Ready,
}

impl Authored {
    const COUNT: usize = 91;
    const ALL: [Self; 1] = [Self::Ready];

    fn index(&self) -> usize {
        42
    }

    fn from_index(value: usize) -> Option<Self> {
        (value == Self::COUNT).then_some(Self::Ready)
    }
}

#[test]
fn omitting_catalog_preserves_authored_associated_items() {
    assert_eq!(Authored::COUNT, 91);
    assert_eq!(Authored::ALL[0].index(), 42);
    assert_eq!(Authored::from_index(91).unwrap().as_str(), "ready");
    assert!(Authored::from_index(0).is_none());
}

mod visibility {
    #[derive(ergonomics::EnumCode)]
    #[code(catalog)]
    pub(super) enum Restricted {
        #[code("inside")]
        Inside,
    }
}

#[test]
fn catalog_items_follow_the_owners_restricted_visibility() {
    use visibility::Restricted;
    let values: [Restricted; 1] = Restricted::ALL;
    assert_eq!(Restricted::COUNT, 1);
    assert_eq!(values[0].index(), 0);
    assert_eq!(Restricted::from_index(0).unwrap().as_str(), "inside");
}
