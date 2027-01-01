#[derive(ergonomics::Access)]
struct Record {
    #[get(option_deref)]
    value: String,
}
fn main() {}
