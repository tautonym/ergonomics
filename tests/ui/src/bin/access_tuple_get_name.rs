#[derive(ergonomics::Access)]
struct Record(#[get(copy)] u8);
fn main() {}
