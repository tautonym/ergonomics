mod shadowed {
    pub(super) trait Copy {}
    pub(super) struct Option;
    pub(super) struct Result;

    pub(super) struct State {
        value: u8,
    }

    pub(super) struct Owner {
        inner: State,
    }

    #[ergonomics::forward(fields = inner, copy)]
    impl Owner {
        /// The authored documentation remains on the generated method.
        #[must_use]
        pub(super) fn value(&self) -> u8;

        pub(super) fn new() -> Self {
            Self {
                inner: State { value: 233 },
            }
        }

        #[cfg(any())]
        fn disabled_handwritten_body(&self) -> MissingType {
            missing_value()
        }

        #[cfg(any())]
        pub(super) fn configured(&self) -> u32 {
            999
        }

        #[cfg(not(any()))]
        pub(super) fn configured(&self) -> u32 {
            u32::from(self.value())
        }
    }

    impl Copy for Owner {}

    pub(super) fn markers<T: Copy>(_: &T) -> (Option, Result) {
        (Option, Result)
    }
}

#[test]
fn output_does_not_depend_on_names_in_the_callers_scope() {
    let owner = shadowed::Owner::new();
    let _ = shadowed::markers(&owner);
    assert_eq!(owner.value(), 233);
    assert_eq!(owner.configured(), 233);
}

mod defined_elsewhere {
    pub(super) struct State {
        pub(super) count: usize,
    }

    pub(super) struct Owner {
        pub(super) inner: State,
    }
}

#[ergonomics::forward(fields = inner, copy)]
impl defined_elsewhere::Owner {
    fn count(&self) -> usize;
}

#[test]
fn qualified_owner_paths_keep_normal_field_access_rules() {
    let owner = defined_elsewhere::Owner {
        inner: defined_elsewhere::State { count: 377 },
    };
    assert_eq!(owner.count(), 377);
}
