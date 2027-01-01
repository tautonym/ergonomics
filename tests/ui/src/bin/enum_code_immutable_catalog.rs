#[derive(ergonomics::EnumCode)]
enum Code {
    #[code("ready")]
    Ready,
}
fn main() {
    Code::CODES[0] = "changed";
}
