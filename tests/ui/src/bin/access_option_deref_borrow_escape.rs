#[derive(ergonomics::Access)]
struct Record {
    #[get(option_deref)]
    value: Option<&'static str>,
}
fn main() {
    let retained = {
        let record = Record {
            value: Some("stored forever"),
        };
        record.value()
    };
    println!("{retained:?}");
}
