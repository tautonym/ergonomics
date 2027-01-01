#[derive(ergonomics::Value)]
#[value(from_str = Self::new, error = ())]
struct Borrowed<'a>(&'a str);
impl<'a> Borrowed<'a> {
    fn new(value: &'a str) -> Result<Self, ()> { Ok(Self(value)) }
}
fn main() {}
