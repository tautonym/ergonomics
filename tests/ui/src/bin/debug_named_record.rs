#[derive(ergonomics::Debug)]
#[debug(named)]
struct Value {
    #[debug(skip)]
    value: u8,
}
fn main() {}
