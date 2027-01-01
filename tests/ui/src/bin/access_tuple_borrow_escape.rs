#[derive(ergonomics::Access)]
struct Record(#[get(name = value)] String);
fn main() {
    let view;
    {
        let record = Record(String::from("local"));
        view = record.value();
    }
    println!("{view}");
}
