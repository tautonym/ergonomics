mod owner {
    #[derive(ergonomics::Access)]
    pub struct Record(#[get(name = inner, vis = pub(self))] u8);
    pub fn make() -> Record {
        Record(3)
    }
}
fn main() {
    let _ = owner::make().inner();
}
