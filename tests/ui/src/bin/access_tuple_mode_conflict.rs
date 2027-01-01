#[derive(ergonomics::Access)]
struct Record(#[get(name = inner, copy, clone)] u8);
fn main() {}
