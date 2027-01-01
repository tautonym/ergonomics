#[derive(ergonomics::Value)]
#[value(try_from = Self::new, error = ())]
struct Count(u8);
impl Count {
    fn new(value: u8) -> Self { Self(value) }
}
fn main() {}
