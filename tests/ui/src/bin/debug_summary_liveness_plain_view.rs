#![forbid(dead_code, unsafe_code)]
#![deny(unreachable_pub)]
#[derive(Debug)]
struct View {
    unread: u8,
}
fn summary(value: &u8) -> View {
    View { unread: *value }
}
#[derive(ergonomics::Debug)]
struct Owner(#[debug(summary = summary)] u8);
fn main() {
    let value = Owner(3);
    assert_eq!(value.0, 3);
    println!("{value:?}");
}
