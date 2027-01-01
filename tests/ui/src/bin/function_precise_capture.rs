#[ergonomics::builder]
fn values() -> impl Iterator<Item = u8> + use<> {
    std::iter::once(1)
}

fn main() {}
