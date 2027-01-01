#![forbid(dead_code, unsafe_code)]
#![deny(unreachable_pub)]
fn summary(value: &u8) -> u8 {
    *value
}
#[derive(ergonomics::Debug)]
struct Owner {
    #[debug(summary = summary)]
    selected: u8,
    unread: u8,
}
fn main() {
    let value = Owner {
        selected: 3,
        unread: 4,
    };
    assert_eq!(value.selected, 3);
    println!("{value:?}");
}
