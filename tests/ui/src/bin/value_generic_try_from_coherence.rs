#[derive(ergonomics::Value)]
#[value(try_from = Self::new, error = ())]
struct Checked<T>(T);
impl<T> Checked<T> {
    fn new(value: T) -> Result<Self, ()> { Ok(Self(value)) }
}
fn main() {}
