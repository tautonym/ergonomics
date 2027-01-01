#[derive(Debug, ergonomics::Error)]
#[error("leaf")]
struct Leaf;
#[derive(Debug, ergonomics::Error)]
#[error("wrapped: {0}")]
struct Wrapper(#[source] Leaf);
fn main() {
    let _: Wrapper = Leaf.into();
}
