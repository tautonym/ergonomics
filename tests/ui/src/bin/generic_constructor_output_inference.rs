struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<E: From<u8>>(value: u8) -> Result<Self, E> {
        Err(E::from(value))
    }
}
fn main() {
    let _ = Case::builder().value(0).build();
}
