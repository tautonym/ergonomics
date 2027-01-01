#[derive(ergonomics::Access)]
struct Record(#[get(name = inner)] String);
fn main() {
    let _ = Record(String::new()).into_inner();
}
