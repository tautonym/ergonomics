#[derive(ergonomics::Access)]
struct Record {
    #[get(const_fn, deref)]
    value: String,
}

fn main() {}
