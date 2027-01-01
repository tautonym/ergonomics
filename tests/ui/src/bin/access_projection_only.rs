#[derive(ergonomics::Access)]
struct Record {
    #[into]
    value: String,
}

fn main() {
    let record = Record {
        value: String::from("owned"),
    };
    let _ = record.value();
}
