#![deny(dead_code)]
#[derive(ergonomics::Debug)]
#[debug(display)]
struct Value(u8);
impl core::fmt::Display for Value {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("hidden")
    }
}
fn main() {
    println!("{:?}", Value(1));
}
