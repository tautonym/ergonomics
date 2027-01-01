#[derive(ergonomics::Access)]
struct Record {
    #[get(copy, receiver)]
    value: u8,
}

fn main() {}
