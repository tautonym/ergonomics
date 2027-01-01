mod generated {
    #[derive(ergonomics::Debug)]
    pub struct Record<'a> {
        pub r#type: &'a str,
        pub count: usize,
    }

    #[derive(ergonomics::Debug)]
    pub struct Pair(pub u8, pub &'static str);

    #[derive(ergonomics::Debug)]
    pub struct Unit;

    #[derive(ergonomics::Debug)]
    pub struct EmptyTuple();

    #[derive(ergonomics::Debug)]
    pub struct EmptyNamed {}

    #[derive(ergonomics::Debug)]
    pub enum Event {
        Ready,
        Tuple(&'static str, u8),
        Named { value: &'static str, sequence: u8 },
        EmptyTuple(),
        EmptyNamed {},
    }

    #[derive(ergonomics::Debug)]
    pub enum Never {}
}

mod standard {
    #[derive(Debug)]
    pub struct Record<'a> {
        pub r#type: &'a str,
        pub count: usize,
    }

    #[derive(Debug)]
    pub struct Pair(pub u8, pub &'static str);

    #[derive(Debug)]
    pub struct Unit;

    #[derive(Debug)]
    pub struct EmptyTuple();

    #[derive(Debug)]
    pub struct EmptyNamed {}

    #[derive(Debug)]
    pub enum Event {
        Ready,
        Tuple(&'static str, u8),
        Named { value: &'static str, sequence: u8 },
        EmptyTuple(),
        EmptyNamed {},
    }
}

fn same_format(generated: &impl std::fmt::Debug, standard: &impl std::fmt::Debug) {
    assert_eq!(format!("{generated:?}"), format!("{standard:?}"));
    assert_eq!(format!("{generated:#?}"), format!("{standard:#?}"));
}

#[test]
fn ordinary_struct_output_matches_standard_derive() {
    let generated = generated::Record {
        r#type: "row",
        count: 3,
    };
    let standard = standard::Record {
        r#type: "row",
        count: 3,
    };
    same_format(&generated, &standard);
    assert_eq!(
        (generated.r#type, generated.count),
        (standard.r#type, standard.count)
    );
    let generated = generated::Pair(7, "seven");
    let standard = standard::Pair(7, "seven");
    same_format(&generated, &standard);
    assert_eq!((generated.0, generated.1), (standard.0, standard.1));
    same_format(&generated::Unit, &standard::Unit);
    same_format(&generated::EmptyTuple(), &standard::EmptyTuple());
    same_format(&generated::EmptyNamed {}, &standard::EmptyNamed {});
}

#[test]
fn ordinary_enum_shapes_match_standard_derive() {
    use generated::Event as Generated;
    use standard::Event as Standard;

    let pairs = [
        (Generated::Ready, Standard::Ready),
        (Generated::Tuple("row", 7), Standard::Tuple("row", 7)),
        (
            Generated::Named {
                value: "row",
                sequence: 7,
            },
            Standard::Named {
                value: "row",
                sequence: 7,
            },
        ),
        (Generated::EmptyTuple(), Standard::EmptyTuple()),
        (Generated::EmptyNamed {}, Standard::EmptyNamed {}),
    ];
    for (generated, standard) in pairs {
        same_format(&generated, &standard);
        match (generated, standard) {
            (Generated::Tuple(a, b), Standard::Tuple(c, d)) => assert_eq!((a, b), (c, d)),
            (
                Generated::Named {
                    value: a,
                    sequence: b,
                },
                Standard::Named {
                    value: c,
                    sequence: d,
                },
            ) => assert_eq!((a, b), (c, d)),
            _ => {}
        }
    }
}

#[test]
fn an_empty_enum_still_implements_debug() {
    fn assert_debug<T: std::fmt::Debug>() {}
    assert_debug::<generated::Never>();
}
