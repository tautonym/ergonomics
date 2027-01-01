#![deny(dead_code)]

trait CloneCapability: Clone {}
impl<T: Clone> CloneCapability for T {}

#[derive(ergonomics::Clone)]
#[clone(bound(T: CloneCapability))]
struct Record<T> {
    used: T,
    unused: u8,
}

fn main() {
    let value = Record {
        used: String::from("used"),
        unused: 1,
    };
    assert_eq!(value.clone().used, value.used);
}
