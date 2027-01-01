#[derive(Debug, ergonomics::Error)]
#[error("value {0:?}")]
struct Failure(
    #[from(no_source)]
    #[source]
    u8,
);
fn main() {}
