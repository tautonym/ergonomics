#[derive(ergonomics::Default)]
struct Value {
    #[default(3)]
    first: u8,
    #[default(first + 1)]
    second: u8,
}
fn main() {}
