#[derive(Debug, ergonomics::Error)]
#[error("value {0:?}")]
struct Failure(
    #[source(deref)]
    #[from(no_source)]
    u8,
);
fn main() {}
