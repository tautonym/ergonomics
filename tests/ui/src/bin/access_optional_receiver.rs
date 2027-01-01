#[derive(ergonomics::Access)]
struct Record {
    #[get(option_ref, receiver = self)]
    value: Option<u8>,
}
fn main() {}
