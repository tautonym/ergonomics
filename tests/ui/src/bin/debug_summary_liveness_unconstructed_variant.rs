#![forbid(dead_code, unsafe_code)]
#![deny(unreachable_pub)]
fn summary(value: &u8) -> u8 {
    *value
}
#[derive(ergonomics::Debug)]
enum Owner {
    Active(#[debug(summary = summary)] u8),
    Unused(#[debug(summary = summary)] u8),
}
fn main() {
    let value = Owner::Active(3);
    if let Owner::Active(inner) = value {
        assert_eq!(inner, 3);
    }
    println!("{value:?}");
}
