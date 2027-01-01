struct NoHash;
#[derive(ergonomics::Hash)]
struct Key(NoHash);
fn main() {}
