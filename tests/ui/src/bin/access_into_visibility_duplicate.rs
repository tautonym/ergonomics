#[derive(ergonomics::Access)]
struct Record {
    #[into(vis = pub, vis = pub(crate))]
    value: u8,
}
fn main() {}
