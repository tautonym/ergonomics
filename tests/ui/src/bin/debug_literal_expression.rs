#[derive(ergonomics::Debug)]
enum Value {
    #[debug(literal = concat!("hid", "den"))]
    Hidden(u8),
}
fn main() {}
