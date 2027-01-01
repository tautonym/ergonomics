struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<T>(value: impl Into<T>) -> Self {
        let _ = value;
        Self
    }
}
fn main() {}

#[test]
fn prior_apit_generic_rejection_now_builds() {
    main();
    let direct = Case::new::<String>("direct");
    let built = Case::builder::<String>().value("built").build();
    assert_eq!(std::mem::size_of_val(&direct), 0);
    assert_eq!(std::mem::size_of_val(&built), 0);
}
