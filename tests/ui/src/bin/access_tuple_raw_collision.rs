#[derive(ergonomics::Access)]
struct Record(#[get(name = r#value)] u8, #[get(name = value)] u16);
fn main() {}
