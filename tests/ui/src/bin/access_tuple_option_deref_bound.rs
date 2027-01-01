#[derive(ergonomics::Access)]
struct Record(#[get(name = value, option_deref)] Option<u8>);

fn main() {}
