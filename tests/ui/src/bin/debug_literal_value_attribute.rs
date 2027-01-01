#[derive(ergonomics::Debug)]
enum Value {
    #[debug = "hidden"]
    Hidden(u8),
}
fn main() {}
