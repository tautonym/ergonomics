#[derive(ergonomics::EnumCode)]
enum Code {
    #[code("ready")]
    Ready,
}
impl Code {
    const CODES: u8 = 1;
}
fn main() {}
