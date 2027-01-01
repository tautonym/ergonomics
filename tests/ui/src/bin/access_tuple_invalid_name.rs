#[derive(ergonomics::Access)]
struct Record(#[get(name = "inner")] u8);
fn main() {}
