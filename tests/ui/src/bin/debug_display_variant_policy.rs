#[derive(ergonomics::Debug)]
#[debug(display)]
enum Value {
    #[debug(skip)]
    Hidden(u8),
}
fn main() {}
