struct CodeParseError;
#[derive(ergonomics::EnumCode)]
#[code(display, from_str)]
enum Code {
    #[code("ready")]
    Ready,
}
fn main() {}
