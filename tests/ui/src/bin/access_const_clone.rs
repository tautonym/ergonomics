#[derive(ergonomics::Access)]
struct Record {
    #[get(clone, const_fn)]
    value: String,
}

fn main() {}
