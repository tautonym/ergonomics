#[derive(ergonomics::Access)]
struct Record(#[get(name = same)] u8, #[into(name = same)] u16);
fn main() {}
