struct Result<T, E>(T, core::marker::PhantomData<E>);
struct Value;
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new() -> Result<Self, ()> {
        Result(Self, core::marker::PhantomData)
    }
}
fn main() {}
