#[derive(Debug, PartialEq, Eq, ergonomics::EnumCode)]
#[code(catalog, display, from_str)]
#[repr(i16)]
enum Outcome {
    #[code("success", alias = "ok")]
    Success = -8,
    #[code("timeout", alias = "late")]
    Timeout = 37,
    #[code("rejected")]
    Rejected = 1024,
}

const CATALOG: [Outcome; Outcome::COUNT] = Outcome::ALL;
const LAST_INDEX: usize = Outcome::Rejected.index();
const LAST: Option<Outcome> = Outcome::from_index(2);
const MISSING: Option<Outcome> = Outcome::from_index(Outcome::COUNT);

#[test]
fn catalog_codes_and_dense_indexes_share_declaration_order() {
    let values: [Outcome; 3] = Outcome::ALL;
    assert_eq!(Outcome::COUNT, 3);
    assert_eq!(Outcome::COUNT, Outcome::CODES.len());
    assert_eq!(
        values,
        [Outcome::Success, Outcome::Timeout, Outcome::Rejected]
    );
    for (index, value) in values.into_iter().enumerate() {
        assert_eq!(value.index(), index);
        assert_eq!(value.as_str(), Outcome::CODES[index]);
        assert_eq!(Outcome::from_index(index), Some(value));
    }
}

#[test]
fn reverse_lookup_rejects_every_tested_out_of_range_position() {
    let lookup: fn(usize) -> Option<Outcome> = Outcome::from_index;
    assert_eq!(lookup(0), Some(Outcome::Success));
    assert_eq!(lookup(Outcome::COUNT - 1), Some(Outcome::Rejected));
    for index in [Outcome::COUNT, Outcome::COUNT + 1, 1024, usize::MAX] {
        assert_eq!(lookup(index), None);
    }
}

#[test]
fn indexes_are_independent_of_numeric_discriminants() {
    assert_eq!(Outcome::Success as i16, -8);
    assert_eq!(Outcome::Timeout as i16, 37);
    assert_eq!(Outcome::Rejected as i16, 1024);
    assert_eq!(Outcome::Success.index(), 0);
    assert_eq!(Outcome::Timeout.index(), 1);
    assert_eq!(Outcome::Rejected.index(), 2);
    assert_eq!(Outcome::from_index(37), None);
}

#[test]
fn aliases_do_not_add_slots_or_change_canonical_labels() {
    assert_eq!(Outcome::parse_code("ok").unwrap().index(), 0);
    assert_eq!("late".parse::<Outcome>().unwrap().index(), 1);
    assert_eq!(Outcome::CODES, ["success", "timeout", "rejected"]);
    assert_eq!(Outcome::ALL.len(), 3);
    assert_eq!(Outcome::parse_code("SUCCESS"), None);
    assert_eq!(Outcome::Timeout.to_string(), "timeout");
}

#[test]
fn every_catalog_expression_produces_an_independent_owned_array() {
    let mut changed = Outcome::ALL;
    changed[0] = Outcome::Rejected;
    assert_eq!(changed[0], Outcome::Rejected);
    assert_eq!(Outcome::ALL[0], Outcome::Success);
    assert_eq!(CATALOG[0], Outcome::Success);
}

#[test]
fn catalog_operations_work_in_valid_constant_expressions() {
    assert_eq!(CATALOG.len(), 3);
    assert_eq!(LAST_INDEX, 2);
    assert_eq!(LAST, Some(Outcome::Rejected));
    assert_eq!(MISSING, None);
    let counts: [u64; Outcome::COUNT] = [0; Outcome::COUNT];
    assert_eq!(counts, [0, 0, 0]);
}
