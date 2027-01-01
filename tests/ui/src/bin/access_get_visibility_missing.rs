#[derive(ergonomics::Access)]
struct Record {
    #[get(vis =)]
    value: u8,
}
fn main() {}
