#[derive(ergonomics::Access)]
struct Record {
    #[get(receiver = self)]
    value: u8,
}

fn main() {}
