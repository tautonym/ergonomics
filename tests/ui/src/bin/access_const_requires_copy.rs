#[derive(ergonomics::Access)]
struct Record {
    #[get(copy, const_fn)]
    value: String,
}

fn main() {}
