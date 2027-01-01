mod hidden {
    #[derive(ergonomics::EnumCode)]
    #[code(display, from_str)]
    enum Code {
        #[code("ready")]
        Ready,
    }
}
fn main() {
    let _: Option<hidden::CodeParseError> = None;
}
