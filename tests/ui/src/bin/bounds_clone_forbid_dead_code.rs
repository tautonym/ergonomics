#![forbid(dead_code)]

trait CloneCapability: Clone {}
impl<T: Clone> CloneCapability for T {}

#[derive(ergonomics::Clone)]
#[clone(bound(T: CloneCapability))]
struct Record<T>(T);

fn main() {
    let record = Record(String::from("live"));
    assert_eq!(record.clone().0, record.0);
}
