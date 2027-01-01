#![deny(dead_code)]
#[derive(ergonomics::Debug)]
#[debug(named)]
struct Value(#[debug(skip)] u8);
fn main() {
    println!("{:?}", Value(1));
}
