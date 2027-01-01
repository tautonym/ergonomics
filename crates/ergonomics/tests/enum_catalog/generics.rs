const LAST_DISCRIMINANT: i32 = -900;

#[derive(ergonomics::EnumCode)]
#[code(catalog)]
#[repr(i32)]
pub enum Generic<const N: usize = 4>
where
    [(); N]: Sized,
{
    #[code("ready", alias = "r")]
    Ready = 70,
    #[code("waiting")]
    Waiting = -1,
    #[code("closed")]
    Closed = LAST_DISCRIMINANT + 8,
}

const SELECTED: [Generic<9>; 3] = Generic::<9>::ALL;
const CLOSED_INDEX: usize = Generic::<9>::Closed.index();

fn catalog<const N: usize>() -> [Generic<N>; 3] {
    Generic::<N>::ALL
}

#[test]
fn const_generics_defaults_and_where_clauses_keep_ordinary_rust_meaning() {
    let defaulted: Generic = Generic::from_index(1).unwrap();
    assert_eq!(defaulted.as_str(), "waiting");
    assert_eq!(Generic::<17>::COUNT, 3);
    assert_eq!(Generic::<17>::CODES, Generic::<4>::CODES);
    for (index, value) in catalog::<17>().into_iter().enumerate() {
        assert_eq!(value.index(), index);
        assert_eq!(value.as_str(), Generic::<17>::CODES[index]);
    }
}

#[test]
fn generic_catalogs_use_literal_array_lengths_and_const_methods() {
    assert_eq!(SELECTED.len(), Generic::<9>::COUNT);
    assert_eq!(CLOSED_INDEX, 2);
    assert_eq!(Generic::<9>::Closed as i32, -892);
    assert_eq!(Generic::<9>::Ready.index(), 0);
    assert_eq!(Generic::<9>::Waiting.index(), 1);
    assert_eq!(
        Generic::<9>::from_index(70).map(|value| value.index()),
        None
    );
}

#[allow(non_camel_case_types)]
#[derive(ergonomics::EnumCode)]
#[code(catalog)]
enum r#type {
    #[code("match")]
    r#match,
    #[code("gen")]
    r#gen,
}

#[test]
fn raw_enum_and_variant_identifiers_keep_their_authored_names() {
    assert_eq!(r#type::COUNT, 2);
    assert_eq!(r#type::r#match.index(), 0);
    assert_eq!(r#type::r#gen.index(), 1);
    for value in r#type::ALL {
        assert_eq!(
            r#type::from_index(value.index()).unwrap().as_str(),
            value.as_str()
        );
    }
}
