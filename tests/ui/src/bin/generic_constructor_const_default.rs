struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<const N: usize = 2>() -> Self {
        Self
    }
}
fn main() {}
