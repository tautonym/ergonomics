enum Result<T, E> {
    Ok(T),
    Err(E),
}
struct Value;
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new() -> Result<Self, ()> {
        Result::Ok(Self)
    }
}
fn main() {}
