#[derive(ergonomics::Access)]
struct Record {
    #[get]
    #[get(copy)]
    value: u8,
}

fn main() {}
