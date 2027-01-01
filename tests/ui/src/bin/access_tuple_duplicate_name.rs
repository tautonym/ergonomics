#[derive(ergonomics::Access)]
struct Record(#[get(name = first, name = second)] u8);
fn main() {}
