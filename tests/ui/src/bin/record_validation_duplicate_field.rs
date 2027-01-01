#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(
    #[validate(first)]
    #[validate(second)]
    u8,
);

fn main() {}
