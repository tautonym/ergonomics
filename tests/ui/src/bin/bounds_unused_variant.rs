#![deny(dead_code)]

trait EqualityCapability: Eq {}
impl<T: Eq> EqualityCapability for T {}

#[derive(PartialEq, ergonomics::Eq)]
#[eq(bound(T: EqualityCapability))]
enum Record<T> {
    Used(T),
    NeverConstructed,
}

fn require_eq<T: Eq>() {}

fn main() {
    require_eq::<Record<u8>>();
    assert!(Record::Used(5_u8) == Record::Used(5));
}
