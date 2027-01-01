#[derive(ergonomics::Access)]
struct Record {
    #[get(const_fn = true)]
    value: u8,
}

fn main() {}
