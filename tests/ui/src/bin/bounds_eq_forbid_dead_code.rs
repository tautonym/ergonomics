#![forbid(dead_code)]

trait EqualityCapability: Eq {}
impl<T: Eq> EqualityCapability for T {}

#[derive(PartialEq, ergonomics::Eq)]
#[eq(bound(T: EqualityCapability))]
struct Record<T>(T);

fn require_eq<T: Eq>() {}

fn main() {
    require_eq::<Record<u8>>();
    assert!(Record(5_u8) == Record(5));
}
