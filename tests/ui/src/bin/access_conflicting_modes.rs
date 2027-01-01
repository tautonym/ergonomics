#[derive(ergonomics::Access)]
struct Record {
    #[get(copy, clone)]
    value: u8,
}

fn main() {}
