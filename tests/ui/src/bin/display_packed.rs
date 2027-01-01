#[derive(ergonomics::Display)]
#[display("{value}")]
#[repr(packed)]
struct Record {
    value: u64,
}
fn main() {}
