mod model {
    pub struct Case;
}
#[ergonomics::builder]
impl model::Case {
    #[builder]
    fn new<model>() -> Self {
        Self
    }
}
fn main() {}
