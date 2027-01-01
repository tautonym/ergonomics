#[derive(ergonomics::EnumCode)]
#[code(catalog)]
enum Mode {
    #[code("ready")]
    Ready(#[code(catalog)] u8),
}
fn main() {}
