#[derive(ergonomics::Value)]
#[value(from_str = Self::new, error = ())]
struct Name(String);
impl Name {
    fn new(value: String) -> Result<Self, ()> { Ok(Self(value)) }
}
fn main() {}
