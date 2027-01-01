#![deny(dead_code)]

trait CopyCapability: Copy {}
impl<T: Copy> CopyCapability for T {}

#[derive(Clone, ergonomics::Copy)]
#[copy(bound(T: CopyCapability))]
struct Record<T>(T);

fn never_called() {}

fn main() {
    let first = Record(8_u8);
    let second = first;
    assert_eq!((first.0, second.0), (8, 8));
}
