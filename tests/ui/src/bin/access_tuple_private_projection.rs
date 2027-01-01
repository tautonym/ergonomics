mod owner {
    #[derive(ergonomics::Access)]
    pub struct Record(#[into(name = into_inner, vis = pub(self))] String);
    pub fn make() -> Record {
        Record(String::from("private"))
    }
}
fn main() {
    let _ = owner::make().into_inner();
}
