#[derive(ergonomics::Access)]
struct Record(#[into(name = into_inner)] String);
fn main() {
    let _ = Record(String::new()).inner();
}
