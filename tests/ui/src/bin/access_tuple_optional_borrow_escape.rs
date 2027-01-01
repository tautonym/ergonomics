#[derive(ergonomics::Access)]
struct Record(#[get(name = value, option_ref)] Option<&'static str>);
fn main() {
    let view;
    {
        let record = Record(Some("static"));
        view = record.value();
    }
    println!("{view:?}");
}
