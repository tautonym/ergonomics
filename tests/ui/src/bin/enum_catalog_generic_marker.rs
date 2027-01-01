#[derive(ergonomics::EnumCode)]
#[code(catalog)]
enum Mode<#[code(catalog)] const N: usize> {
    #[code("ready")]
    Ready,
}
fn main() {}
