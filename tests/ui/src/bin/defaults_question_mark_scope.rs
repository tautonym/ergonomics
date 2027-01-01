#[derive(ergonomics::Default)]
struct Value {
    #[default(Result::<u8, ()>::Ok(3)?)]
    count: u8,
}
fn main() {}
