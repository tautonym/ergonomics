mod primitive_names {
    #[allow(non_camel_case_types)]
    pub struct usize;

    #[derive(ergonomics::EnumCode)]
    #[code(catalog)]
    pub enum Choice {
        #[code("some")]
        Some,
        #[code("none")]
        None,
        #[code("ok")]
        Ok,
        #[code("err")]
        Err,
    }
}

#[test]
fn qualified_primitives_and_options_resist_authored_names() {
    let _authored = primitive_names::usize;
    use primitive_names::Choice;
    let index: fn(&Choice) -> usize = Choice::index;
    let lookup: fn(usize) -> Option<Choice> = Choice::from_index;
    for value in Choice::ALL {
        assert_eq!(lookup(index(&value)).unwrap().as_str(), value.as_str());
    }
    assert!(lookup(usize::MAX).is_none());
}

mod names {
    #![allow(non_upper_case_globals)]

    pub const index: usize = 99;

    #[derive(ergonomics::EnumCode)]
    #[code(catalog)]
    pub enum Choice<
        const index: usize,
        const __ergonomics_code_index: usize,
        const ALL: usize,
        const COUNT: usize,
    > {
        #[code("ready")]
        Ready,
        #[code("closed")]
        Closed,
    }
}

#[test]
fn generated_parameter_names_avoid_enum_const_parameters_and_ordinary_constants() {
    type Selected = names::Choice<7, 8, 9, 10>;
    assert_eq!(names::index, 99);
    assert_eq!(Selected::COUNT, 2);
    assert_eq!(Selected::from_index(1).unwrap().as_str(), "closed");
    assert!(Selected::from_index(names::index).is_none());
    assert_eq!(Selected::ALL[0].index(), 0);
}
