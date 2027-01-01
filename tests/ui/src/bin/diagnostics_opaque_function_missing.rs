#[ergonomics::builder]
fn opaque<'a>(value: &'a str) -> Option<impl std::fmt::Display> {
    Some(value.len())
}

fn main() {
    let _ = opaque_builder().call();
}
