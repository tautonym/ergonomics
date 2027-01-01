struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<T = u8>() -> Self {
        Self
    }
}
fn main() {}
