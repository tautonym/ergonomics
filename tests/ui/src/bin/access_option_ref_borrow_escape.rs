#[derive(ergonomics::Access)]
struct Record {
    #[get(option_ref)]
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
