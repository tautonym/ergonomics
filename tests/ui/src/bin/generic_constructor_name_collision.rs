struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<CaseBuilder>() -> Self {
        Self
    }
}
fn main() {}
