#[derive(ergonomics::EnumCode)]
enum Code {
    #[code("ready")]
    Ready,
}
impl Code {
    fn parse_code(_: &str) -> Option<Self> {
        None
    }
}
fn main() {}
