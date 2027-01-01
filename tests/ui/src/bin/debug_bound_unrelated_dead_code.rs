#![deny(warnings)]
trait Policy: core::fmt::Debug {}
impl Policy for u8 {}
trait Unused {}
#[derive(ergonomics::Debug)]
#[debug(bound(T: Policy))]
struct Value<T>(T);
fn main() {
    let value = Value(7_u8);
    println!("{value:?}: {}", value.0);
}
