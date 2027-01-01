#[derive(ergonomics::Access)]
struct Record {
    #[get(receiver = self, clone)]
    value: String,
}

fn main() {}
