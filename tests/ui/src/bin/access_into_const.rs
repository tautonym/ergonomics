#[derive(ergonomics::Access)]
struct Record {
    #[into(const_fn)]
    value: u8,
}

fn main() {}
