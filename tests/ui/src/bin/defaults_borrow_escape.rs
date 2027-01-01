#[derive(ergonomics::Default)]
struct Value<'a> {
    #[default(String::from("temporary").as_str())]
    text: &'a str,
}
fn main() {}
