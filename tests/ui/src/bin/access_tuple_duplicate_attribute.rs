#[derive(ergonomics::Access)]
struct Record(
    #[get(name = first)]
    #[get(name = second)]
    u8,
);
fn main() {}
