#[derive(ergonomics::EnumCode)]
#[code(display, from_str)]
enum Code {
    #[code("ready")]
    Ready,
}
fn require_copy<T: Copy>() {}
fn main() {
    require_copy::<CodeParseError>();
}
