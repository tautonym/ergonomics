struct Value;
type Alias = Value;
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new() -> Alias {
        Self
    }
}
fn main() {}
