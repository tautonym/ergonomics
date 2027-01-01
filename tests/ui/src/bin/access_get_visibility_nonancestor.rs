mod other {}
mod owner {
    #[derive(ergonomics::Access)]
    pub struct Record {
        #[get(vis = pub(in crate::other))]
        value: u8,
    }
}
fn main() {}
