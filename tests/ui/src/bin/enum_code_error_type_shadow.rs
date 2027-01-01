#[derive(ergonomics::EnumCode)]
#[code(from_str)]
enum Code<CodeParseError> {
    #[code("ready")]
    Ready,
}

fn main() {}
