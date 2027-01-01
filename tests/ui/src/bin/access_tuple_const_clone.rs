#[derive(ergonomics::Access)]
struct Record(#[get(name = inner, clone, const_fn)] String);
fn main() {}
