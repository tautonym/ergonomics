#[derive(ergonomics::Access)]
struct Record {
    #[get(mutable)]
    value: u8,
}

fn main() {}
