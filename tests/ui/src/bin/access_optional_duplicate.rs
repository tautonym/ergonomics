#[derive(ergonomics::Access)]
struct Record {
    #[get(option_ref, option_ref)]
    value: Option<u8>,
}
fn main() {}
