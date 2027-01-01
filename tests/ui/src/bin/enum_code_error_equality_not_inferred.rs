#[derive(ergonomics::EnumCode)]
#[code(display, from_str)]
enum Code {
    #[code("ready")]
    Ready,
}
fn compare(a: CodeParseError, b: CodeParseError) -> bool {
    a == b
}
fn main() {}
