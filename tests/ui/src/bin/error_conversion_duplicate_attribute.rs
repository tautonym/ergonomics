#[derive(Debug, ergonomics::Error)]
#[error("value {0:?}")]
struct Failure(
    #[from]
    #[from(no_source)]
    u8,
);
fn main() {}
