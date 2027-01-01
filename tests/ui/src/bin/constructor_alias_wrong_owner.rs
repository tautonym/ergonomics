struct Value;
struct Other;
type Reply = core::result::Result<Other, ()>;
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new() -> Reply {
        Ok(Other)
    }
}
fn main() {}
