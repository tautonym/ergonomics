#[derive(ergonomics::Value)]
#[value(try_from = Self::new)]
struct Value(u8);
impl Value {
    fn new(value: u8) -> Result<Self, ()> { Ok(Self(value)) }
}
fn main() {}
