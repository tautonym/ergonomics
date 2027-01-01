#[derive(ergonomics::EnumCode)]
enum Code {
    #[code("ready")]
    Ready,
}
fn main() {
    let _: Code = "ready".parse().unwrap();
}
