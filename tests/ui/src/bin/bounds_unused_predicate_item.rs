#![deny(dead_code)]

#[derive(ergonomics::Clone)]
#[clone(bound([u8; { fn never_called() {} 1 }]: Clone))]
struct Record(u8);

fn main() {
    let record = Record(7);
    assert_eq!(record.clone().0, record.0);
}
