struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    async fn new<T>(value: T) -> Self {
        let _ = value;
        Self
    }
}
fn main() {}
