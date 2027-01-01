#[derive(ergonomics::EnumCode)]
enum Code {
    #[code("ready", alias = "r")]
    First,
    #[code("closed", alias = "r")]
    Second,
}
fn main() {}
