#[derive(ergonomics::Access)]
struct Record {
    #[get(vis = pub, vis = pub(crate))]
    value: u8,
}
fn main() {}
