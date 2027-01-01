#[derive(ergonomics::Value)]
#[value(from, try_from = Self::new, error = ())]
struct Value(u8);
impl Value {
    fn new(value: u8) -> Result<Self, ()> { Ok(Self(value)) }
}
fn main() {}
