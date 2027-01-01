#[derive(ergonomics::EnumCode)]
enum Code {
    #[code("ready", alias = "closed")]
    First,
    #[code("closed")]
    Second,
}
fn main() {}
