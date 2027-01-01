#[derive(ergonomics::EnumCode)]
#[code(from_str(error = String))]
enum Code {
    #[code("ready")]
    Ready,
}
fn main() {}
