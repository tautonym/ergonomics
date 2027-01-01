#[derive(ergonomics::EnumCode)]
enum Code {
    #[code("ready")]
    Ready,
}
impl Code {
    fn as_str(&self) -> &str {
        "custom"
    }
}
fn main() {}
