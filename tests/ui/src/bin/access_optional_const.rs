#[derive(ergonomics::Access)]
struct Record {
    #[get(option_deref, const_fn)]
    value: Option<String>,
}
fn main() {}
