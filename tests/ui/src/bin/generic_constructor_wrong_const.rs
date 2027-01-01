struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<const N: usize>(value: [u8; N]) -> Self {
        let _ = value;
        Self
    }
}
fn main() {
    let _ = Case::builder::<2>().value([1, 2, 3]);
}
