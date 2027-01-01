trait Representation { type Inner; }
#[derive(ergonomics::Value)]
#[value(try_from = Self::new, error = ())]
struct Checked<T: Representation>(T::Inner);
impl<T: Representation> Checked<T> {
    fn new(value: T::Inner) -> Result<Self, ()> { Ok(Self(value)) }
}
fn main() {}
