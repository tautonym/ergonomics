type Reply<T> = Option<T>;
struct Value;
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new() -> Reply<Self> {
        Some(Self)
    }
}
fn main() {}
