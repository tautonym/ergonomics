#[derive(ergonomics::EnumCode)]
enum Code {
    #[code("ready")]
    First,
    #[code("closed", alias = "ready")]
    Second,
}
fn main() {}
