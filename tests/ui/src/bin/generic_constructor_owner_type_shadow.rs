struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<Case>() -> Self {
        Self
    }
}
fn main() {}
