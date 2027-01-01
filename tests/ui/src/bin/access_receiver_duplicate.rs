#[derive(ergonomics::Access)]
struct Record {
    #[get(copy, receiver = self, receiver = self)]
    value: u8,
}

fn main() {}
