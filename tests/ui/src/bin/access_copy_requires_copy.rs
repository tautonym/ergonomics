#[derive(ergonomics::Access)]
struct Record {
    #[get(copy)]
    value: String,
}

fn main() {}
