#[derive(ergonomics::Ord)]
#[ord(bound = "T: Ord")]
struct Key<T>(T);
fn main() {}
