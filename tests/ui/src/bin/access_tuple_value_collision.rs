#[derive(ergonomics::Access, ergonomics::Value)]
#[value(into_inner)]
struct Record(#[into(name = into_inner)] String);
fn main() {}
