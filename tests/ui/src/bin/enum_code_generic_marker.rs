#[derive(ergonomics::EnumCode)]
enum Code<#[code("count")] const N: usize> {
    #[code("ready")]
    Ready,
}
fn main() {}
