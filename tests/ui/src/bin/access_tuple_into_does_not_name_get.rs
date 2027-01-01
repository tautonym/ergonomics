#[derive(ergonomics::Access)]
struct Record(
    #[get]
    #[into(name = into_inner)]
    String,
);
fn main() {}
