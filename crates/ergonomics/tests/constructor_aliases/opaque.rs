use std::fmt;

type Reply<T, E> = core::result::Result<T, E>;
struct Opaque;

#[ergonomics::builder]
impl Opaque {
    #[builder]
    fn new<'a>(message: &'a str) -> Reply<Self, impl fmt::Display + 'a> {
        Err(message)
    }
}

#[test]
fn an_alias_can_carry_an_opaque_error_with_its_authored_borrow() {
    let message = String::from("specific failure");
    let Err(error) = Opaque::builder().message(message.as_str()).build() else {
        panic!("constructor always fails");
    };
    assert_eq!(error.to_string(), message);
}

struct NestedOpaque;

#[ergonomics::builder]
impl NestedOpaque {
    #[builder]
    fn new<'a>(message: &'a str) -> Reply<Self, Option<impl fmt::Display + 'a>> {
        Err(Some(message))
    }
}

#[test]
fn nested_opaque_errors_keep_the_existing_completion_path() {
    let message = String::from("nested failure");
    let Err(Some(error)) = NestedOpaque::builder().message(message.as_str()).build() else {
        panic!("constructor always returns an optional error");
    };
    assert_eq!(error.to_string(), message);
}

mod binding_names {
    pub struct Named(pub usize);
    pub type Result<T> = core::result::Result<T, ()>;

    #[ergonomics::builder]
    impl Named {
        #[builder]
        pub fn new<const RESULT: usize>(result: usize, value: usize) -> Result<Self> {
            Ok(Self(result + value + RESULT))
        }
    }
}

#[test]
fn generated_proof_locals_do_not_capture_input_names_or_const_arguments() {
    let result = binding_names::Named::builder::<3>()
        .result(4)
        .value(5)
        .build()
        .unwrap();
    assert_eq!(result.0, 12);
}

mod constant_name {
    const SOURCE: usize = 17;
    use self::SOURCE as __ergonomics_result;

    pub struct Named(pub usize);
    type Reply<T> = core::result::Result<T, ()>;

    #[ergonomics::builder]
    impl Named {
        #[builder]
        pub fn new() -> Reply<Self> {
            Ok(Self(__ergonomics_result))
        }
    }
}

mod static_name {
    static SOURCE: usize = 19;
    use self::SOURCE as __ergonomics_result;

    pub struct Named(pub usize);
    type Reply<T> = core::result::Result<T, ()>;

    #[ergonomics::builder]
    impl Named {
        #[builder]
        pub fn new() -> Reply<Self> {
            Ok(Self(__ergonomics_result))
        }
    }
}

#[test]
fn generated_result_bindings_are_hygienic_with_visible_constants_and_statics() {
    assert_eq!(constant_name::Named::builder().build().unwrap().0, 17);
    assert_eq!(static_name::Named::builder().build().unwrap().0, 19);
}
