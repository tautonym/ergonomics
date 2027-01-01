mod helpers {
    fn double(value: u16) -> u16 {
        value * 2
    }

    #[ergonomics::extension(pub(super) NumberExt)]
    impl u16 {
        fn doubled(&self) -> u16 {
            double(*self)
        }

        fn r#match(&self, r#type: u16) -> bool {
            *self == r#type
        }

        fn counted_down(&self) -> u16 {
            match *self {
                0 => 0,
                value => 1 + (value - 1).counted_down(),
            }
        }
    }
}

#[test]
fn module_helpers_raw_names_and_trait_recursion_retain_their_scope() {
    use helpers::NumberExt;

    assert_eq!(7_u16.doubled(), 14);
    assert!(7_u16.r#match(7));
    assert_eq!(7_u16.counted_down(), 7);
}

mod first {
    #[ergonomics::extension(pub TextExt)]
    impl String {
        fn description(&self) -> &'static str {
            "first"
        }
    }
}

mod second {
    #[ergonomics::extension(pub TextExt)]
    impl String {
        fn description(&self) -> &'static str {
            "second"
        }
    }
}

#[test]
fn separate_traits_keep_explicit_qualification_for_same_named_operations() {
    let text = String::from("scope");
    assert_eq!(first::TextExt::description(&text), "first");
    assert_eq!(second::TextExt::description(&text), "second");
}

#[ergonomics::extension(CapacityExt)]
impl std::string::String {
    fn capacity(&self) -> usize {
        usize::MAX
    }
}

#[test]
fn inherent_methods_keep_their_normal_precedence() {
    let text = String::with_capacity(16);
    assert_eq!(text.capacity(), String::capacity(&text));
    assert_eq!(CapacityExt::capacity(&text), usize::MAX);
}

#[test]
fn a_group_can_use_an_ordinary_block_local_trait_scope() {
    #[ergonomics::extension(LocalExt)]
    impl u16 {
        fn advanced(&self) -> u16 {
            self + 1
        }
    }

    assert_eq!(7_u16.advanced(), 8);
    assert_eq!(LocalExt::advanced(&7_u16), 8);
}
