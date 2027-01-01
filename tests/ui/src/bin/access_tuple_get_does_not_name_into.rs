#[derive(ergonomics::Access)]
struct Record(
    #[get(name = value)]
    #[into]
    String,
);
fn main() {}
