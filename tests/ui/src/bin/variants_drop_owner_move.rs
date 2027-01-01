#[derive(ergonomics::Variants)]
enum Owner {
    #[variant(try_into)]
    Data(String),
}

impl Drop for Owner {
    fn drop(&mut self) {}
}

fn main() {}
