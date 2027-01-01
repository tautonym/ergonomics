#[derive(ergonomics::Display)]
#[display("{value:width$}")]
struct Record {
    value: u8,
    width: usize,
}
fn main() {}
