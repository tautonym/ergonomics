#[repr(packed)]
#[derive(ergonomics::Access)]
struct Record(#[get(name = inner, copy)] u8);
fn main() {}
