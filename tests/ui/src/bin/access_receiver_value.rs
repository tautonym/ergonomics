#[derive(ergonomics::Access)]
struct Record {
    #[get(copy, receiver = &self)]
    value: u8,
}

fn main() {}
