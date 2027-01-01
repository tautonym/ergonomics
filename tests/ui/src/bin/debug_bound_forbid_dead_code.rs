#![forbid(dead_code)]
pub trait Policy: core::fmt::Debug {}
impl Policy for u8 {}
#[derive(ergonomics::Debug)]
#[debug(bound(T: Policy))]
pub struct Value<T>(pub T);
fn main() {
    let _ = Value(7_u8);
}
