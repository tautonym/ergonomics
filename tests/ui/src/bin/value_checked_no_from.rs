#[derive(ergonomics::Value)]
#[value(try_from = Self::new, error = ())]
struct Topic(String);
impl Topic {
    fn new(value: String) -> Result<Self, ()> {
        if value.is_empty() { Err(()) } else { Ok(Self(value)) }
    }
}
fn main() {
    let _: Topic = String::new().into();
}
