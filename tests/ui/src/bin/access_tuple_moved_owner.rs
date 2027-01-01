#[derive(ergonomics::Access)]
struct Record(
    #[get(name = inner)]
    #[into(name = into_inner)]
    String,
);
fn main() {
    let record = Record(String::from("owned"));
    let _ = record.into_inner();
    let _ = record.inner();
}
