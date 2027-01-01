#![forbid(dead_code, unsafe_code)]
#![deny(unreachable_pub)]
struct View {
    selected: u8,
    unselected: u8,
}
fn summary(value: &u8) -> View {
    View {
        selected: *value,
        unselected: 7,
    }
}
#[derive(ergonomics::Debug)]
struct Owner(#[debug(summary = summary, flatten(selected))] u8);
fn main() {
    let value = Owner(3);
    assert_eq!(value.0, 3);
    println!("{value:?}");
}
