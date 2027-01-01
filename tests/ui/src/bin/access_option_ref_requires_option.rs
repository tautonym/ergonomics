#[derive(ergonomics::Access)]
struct Record {
    #[get(option_ref)]
    value: u8,
}
fn main() {}
