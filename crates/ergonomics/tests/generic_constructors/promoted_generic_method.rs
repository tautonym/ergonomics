struct Value;

#[ergonomics::builder]
impl Value {
    #[builder]
    fn new<T>(value: T) -> Self {
        let _ = value;
        Self
    }
}

fn main() {}

#[test]
fn prior_generic_method_rejection_now_builds() {
    main();
    let direct = Value::new(4_u8);
    let inferred = Value::builder().value(String::from("inferred")).build();
    let explicit = Value::builder::<u16>().value(9).build();
    assert_eq!(std::mem::size_of_val(&direct), 0);
    assert_eq!(std::mem::size_of_val(&inferred), 0);
    assert_eq!(std::mem::size_of_val(&explicit), 0);
}
