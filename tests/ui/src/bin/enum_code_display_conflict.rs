#[derive(ergonomics::EnumCode)]
#[code(display, from_str)]
enum Code {
    #[code("ready")]
    Ready,
}
impl core::fmt::Display for Code {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("ready")
    }
}
fn main() {}
