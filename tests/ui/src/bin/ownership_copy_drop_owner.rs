#[derive(ergonomics::Clone, ergonomics::Copy)]
struct Owner(u8);

impl Drop for Owner {
    fn drop(&mut self) {}
}

fn main() {}
