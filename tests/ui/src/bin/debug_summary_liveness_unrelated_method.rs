#![forbid(dead_code, unsafe_code)]
#![deny(unreachable_pub)]
fn summary(value: &u8) -> u8 {
    *value
}
#[derive(ergonomics::Debug)]
struct Owner(#[debug(summary = summary)] u8);
fn main() {
    let value = Owner(3);
    assert_eq!(value.0, 3);
    assert_eq!(format!("{value:?}"), "Owner(3)");
}
impl Owner {
    fn unrelated_method(&self) {}
}
