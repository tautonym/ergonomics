#[derive(ergonomics::Access)]
struct Record(#[get(name = number, copy, receiver = self)] u8, String);
fn main() {}
