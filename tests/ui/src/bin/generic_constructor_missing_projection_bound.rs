struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<I>(values: I) -> Self
    where
        I: Iterator,
        I::Item: Copy,
    {
        let _ = values;
        Self
    }
}
fn main() {
    let _ = Case::builder()
        .values(vec![String::from("owned")].into_iter())
        .build();
}
