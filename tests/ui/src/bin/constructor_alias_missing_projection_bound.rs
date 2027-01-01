trait Family {
    type Reply<T>;
}
struct Value;
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new<P: Family>(value: P::Reply<Self>) -> P::Reply<Self> {
        value
    }
}
fn main() {}
