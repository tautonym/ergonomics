#[derive(ergonomics::Access)]
struct Record {
    #[get(option_ref, copy)]
    value: Option<u8>,
}
fn main() {}
