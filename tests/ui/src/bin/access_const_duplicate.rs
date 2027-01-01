#[derive(ergonomics::Access)]
struct Record {
    #[get(const_fn, const_fn)]
    value: u8,
}

fn main() {}
