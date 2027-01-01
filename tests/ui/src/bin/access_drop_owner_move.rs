#[derive(ergonomics::Access)]
struct Owner {
    #[into]
    value: String,
}

impl Drop for Owner {
    fn drop(&mut self) {}
}

fn main() {}
