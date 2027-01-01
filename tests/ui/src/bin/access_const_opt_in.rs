#[derive(ergonomics::Access)]
struct Record {
    #[get(copy)]
    value: u8,
}

const VALUE: u8 = Record { value: 1 }.value();

fn main() {
    let _ = VALUE;
}
