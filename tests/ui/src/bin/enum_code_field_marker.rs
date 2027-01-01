#[derive(ergonomics::EnumCode)]
enum Code {
    #[code("ready")]
    Ready(#[code("payload")] u8),
}
fn main() {}
