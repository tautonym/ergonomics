trait Family {
    type Reply<T>;
}
struct Optional;
impl Family for Optional {
    type Reply<T> = Option<T>;
}
struct Value;
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new() -> <Optional as Family>::Reply<Self> {
        Some(Self)
    }
}
fn main() {}
