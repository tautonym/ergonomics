#[derive(ergonomics::Access)]
struct Record {
    value: u8,
}

fn main() {
    let record = Record { value: 1 };
    let _ = record.value();
}
