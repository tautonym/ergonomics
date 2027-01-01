#[derive(ergonomics::Access)]
struct Record(#[get(name = inner, option_ref, const_fn)] Option<String>);
fn main() {}
