#[derive(ergonomics::Debug)]
#[debug(named)]
enum Value {
    Hidden {
        #[debug(skip)]
        value: u8,
    },
    Ready,
}
fn main() {}
