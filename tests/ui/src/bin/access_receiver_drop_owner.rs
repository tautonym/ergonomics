#[derive(ergonomics::Access)]
struct DropOwner {
    #[get(copy, receiver = self)]
    id: u8,
}

impl Drop for DropOwner {
    fn drop(&mut self) {}
}

fn main() {}
