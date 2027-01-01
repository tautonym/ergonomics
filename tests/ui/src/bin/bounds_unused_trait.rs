#![deny(dead_code)]

trait CloneCapability: Clone {}
impl<T: Clone> CloneCapability for T {}

#[derive(ergonomics::Clone)]
#[clone(bound(T: CloneCapability))]
struct Record<T>(T);

trait UnusedPolicy {}

fn main() {
    let value = Record(String::from("used"));
    assert_eq!(value.clone().0, value.0);
}
