struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    async fn new(value: impl AsRef<str>) -> Self {
        let _ = value;
        Self
    }
}
fn main() {}
