//! Consumer regressions found during independent Value generation review.

mod primitive_shadowing {
    #[allow(non_camel_case_types)]
    struct str(usize);

    #[derive(ergonomics::Value)]
    #[value(from_str = Self::parse, error = (), into_inner)]
    struct Length(usize);

    impl Length {
        fn parse(input: &core::primitive::str) -> Result<Self, ()> {
            Ok(Self(input.len()))
        }
    }

    #[test]
    fn parsing_uses_the_primitive_string_type_when_a_module_type_shadows_str() {
        assert_eq!("record".parse::<Length>().unwrap().into_inner(), 6);
        let local = str(7);
        assert_eq!(local.0, 7);
    }
}

mod owner_projections {
    trait Factory: Sized {
        type Input;
        type Failure;

        fn checked(input: Self::Input) -> Result<Self, Self::Failure>;
        fn parse(input: &str) -> Result<Self, Self::Failure>;
    }

    // Deliberately has no Debug or Error implementation: neither conversion
    // trait requires those contracts from its associated error type.
    enum Failure {
        Empty,
    }

    #[derive(ergonomics::Value)]
    #[value(
        try_from = <Self as Factory>::checked,
        from_str = <Self as Factory>::parse,
        error = <Self as Factory>::Failure,
        as_ref,
        into_inner,
    )]
    struct Projected(<Self as Factory>::Input);

    impl Factory for Projected {
        type Input = Vec<u8>;
        type Failure = Failure;

        fn checked(input: Self::Input) -> Result<Self, Self::Failure> {
            if input.is_empty() {
                Err(Failure::Empty)
            } else {
                Ok(Self(input))
            }
        }

        fn parse(input: &str) -> Result<Self, Self::Failure> {
            Self::checked(input.as_bytes().to_vec())
        }
    }

    #[test]
    fn qualified_factory_paths_and_associated_types_remain_in_the_owner_scope() {
        let input = vec![1, 2, 3];
        let allocation = input.as_ptr();
        let value = match Projected::try_from(input) {
            Ok(value) => value,
            Err(_) => panic!("nonempty value should be accepted"),
        };
        let borrowed: &Vec<u8> = value.as_ref();
        assert_eq!(borrowed.as_ptr(), allocation);
        let extracted = value.into_inner();
        assert_eq!(extracted.as_ptr(), allocation);
        assert_eq!(extracted, [1, 2, 3]);

        let parsed = match "record".parse::<Projected>() {
            Ok(value) => value,
            Err(_) => panic!("nonempty input should be accepted"),
        };
        assert_eq!(parsed.into_inner(), b"record");
        assert!(matches!(
            Projected::try_from(Vec::new()),
            Err(Failure::Empty)
        ));
        assert!(matches!("".parse::<Projected>(), Err(Failure::Empty)));
    }
}
