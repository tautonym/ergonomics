#[derive(ergonomics::Access)]
struct Record {
    #[get(deref)]
    value: u8,
}

fn main() {}
