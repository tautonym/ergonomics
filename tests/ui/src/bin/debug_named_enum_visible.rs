#[derive(ergonomics::Debug)]
#[debug(named)]
enum Value {
    Hidden(#[debug(skip)] u8),
    Visible(u8),
}
fn main() {}
