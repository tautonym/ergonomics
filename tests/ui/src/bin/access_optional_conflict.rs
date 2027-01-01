#[derive(ergonomics::Access)]
struct Record {
    #[get(option_ref, option_deref)]
    value: Option<String>,
}
fn main() {}
