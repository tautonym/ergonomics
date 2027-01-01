#[derive(ergonomics::EnumCode)]
enum Code {
    #[code("\u{72}eady")]
    First,
    #[code(r"ready")]
    Second,
}
fn main() {}
