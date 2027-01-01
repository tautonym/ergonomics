#[ergonomics::builder]
fn r#match<const N: usize>(
    r#type: u8,
    build: usize,
    #[builder(default = N)] count: usize,
) -> (u8, usize, usize) {
    (r#type, build, count)
}

#[ergonomics::builder]
fn value(mut value: String) -> String {
    value.push('!');
    value
}

#[test]
fn raw_names_build_inputs_and_function_name_parameters_keep_their_meaning() {
    let result = match_builder::<7>().r#type(2).build(3).call();
    assert_eq!(result, (2, 3, 7));
    assert_eq!(
        value_builder().value(String::from("hello")).call(),
        "hello!"
    );
}

#[ergonomics::builder]
fn values(#[builder(default = 3)] count: usize) -> impl Iterator<Item = usize> {
    0..count
}

#[test]
fn opaque_return_types_remain_usable_through_their_traits() {
    assert_eq!(
        values_builder().count(4).call().collect::<Vec<_>>(),
        [0, 1, 2, 3]
    );
    assert_eq!(values(2).collect::<Vec<_>>(), [0, 1]);
}

mod exposed {
    #[ergonomics::builder]
    pub fn read_limit(#[builder(default = 16)] value: usize) -> usize {
        value
    }

    pub fn start() -> ReadLimitBuilder {
        read_limit_builder()
    }
}

#[test]
fn generated_public_entry_and_builder_type_are_accessible() {
    let builder: exposed::ReadLimitBuilder = exposed::start();
    assert_eq!(builder.value(8).call(), 8);
    assert_eq!(exposed::read_limit_builder().call(), 16);
}

#[ergonomics::builder]
#[track_caller]
fn caller_location() -> &'static std::panic::Location<'static> {
    std::panic::Location::caller()
}

#[test]
fn synchronous_calls_preserve_track_caller_locations() {
    let direct_line = line!() + 1;
    let direct = caller_location();
    assert_eq!(direct.line(), direct_line);

    let named_line = line!() + 1;
    let named = caller_location_builder().call();
    assert_eq!(named.line(), named_line);
    assert_eq!(named.file(), file!());
}
