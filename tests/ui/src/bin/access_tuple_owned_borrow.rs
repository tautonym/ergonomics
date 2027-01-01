#[derive(ergonomics::Access)]
struct Record(#[get(name = inner, receiver = self)] u8);
fn main() {}
