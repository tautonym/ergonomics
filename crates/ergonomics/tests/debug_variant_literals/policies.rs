#![forbid(dead_code)]

struct Opaque;

struct Counts {
    count: usize,
}

#[derive(ergonomics::Debug)]
#[debug(explicit)]
enum Mixed<T, U> {
    First(#[debug(show)] U),
    #[debug(literal = "hidden first")]
    Hidden(T),
    Summary {
        #[debug(summary = Self::summarize, flatten(count))]
        values: Vec<T>,
    },
    Last {
        #[debug(show)]
        sequence: U,
    },
    #[debug(literal = "hidden last")]
    End {
        secret: T,
    },
}

impl<T, U> Mixed<T, U> {
    fn summarize(values: &[T]) -> Counts {
        Counts {
            count: values.len(),
        }
    }
}

#[test]
fn mixed_variants_preserve_native_bounds_field_alignment_and_private_callbacks() {
    let cases = [
        (Mixed::First(7), "First(7)"),
        (Mixed::Hidden(Opaque), "hidden first"),
        (
            Mixed::Summary {
                values: vec![Opaque, Opaque],
            },
            "Summary { count: 2 }",
        ),
        (Mixed::Last { sequence: 9 }, "Last { sequence: 9 }"),
        (Mixed::End { secret: Opaque }, "hidden last"),
    ];
    for (value, expected) in cases {
        assert_eq!(format!("{value:?}"), expected);
        match value {
            Mixed::First(value) | Mixed::Last { sequence: value } => assert!(value > 0),
            Mixed::Hidden(secret) | Mixed::End { secret } => assert!(matches!(secret, Opaque)),
            Mixed::Summary { values } => assert_eq!(values.len(), 2),
        }
    }
}

#[derive(ergonomics::Debug)]
#[debug(explicit, named, non_exhaustive)]
enum Framed<T> {
    #[debug(literal = "opaque")]
    Secret(T),
    Native(#[debug(omit)] T),
    Named {
        #[debug(show)]
        count: usize,
    },
    Unit,
}

#[test]
fn container_shape_options_apply_only_to_native_variants() {
    let secret = Framed::Secret(Opaque);
    let native = Framed::Native(Opaque);
    let named = Framed::<Opaque>::Named { count: 3 };
    assert_eq!(format!("{secret:?}"), "opaque");
    assert_eq!(format!("{secret:#?}"), "opaque");
    assert_eq!(format!("{native:?}"), "Native { .. }");
    assert_eq!(format!("{named:?}"), "Named { count: 3, .. }");
    assert_eq!(format!("{:?}", Framed::<Opaque>::Unit), "Unit");
    assert_eq!(format!("{:#?}", Framed::<Opaque>::Unit), "Unit");
    if let Framed::Secret(payload) | Framed::Native(payload) = secret {
        assert!(matches!(payload, Opaque));
    }
    if let Framed::Named { count } = named {
        assert_eq!(count, 3);
    }
}

#[derive(ergonomics::Debug)]
enum Ordinary<T> {
    #[debug(literal = "private")]
    Hidden(T),
    Visible {
        r#type: u8,
    },
}

#[derive(Debug)]
enum Native {
    Visible { r#type: u8 },
}

#[test]
fn ordinary_unannotated_variants_keep_standard_pretty_output() {
    let value = Ordinary::<Opaque>::Visible { r#type: 8 };
    let native = Native::Visible { r#type: 8 };
    assert_eq!(format!("{value:?}"), format!("{native:?}"));
    assert_eq!(format!("{value:#?}"), format!("{native:#?}"));
    let hidden = Ordinary::Hidden(Opaque);
    assert_eq!(format!("{hidden:#?}"), "private");
    if let Ordinary::Visible { r#type } = value {
        let Native::Visible { r#type: expected } = native;
        assert_eq!(r#type, expected);
    }
    if let Ordinary::Hidden(payload) = hidden {
        assert!(matches!(payload, Opaque));
    }
}
