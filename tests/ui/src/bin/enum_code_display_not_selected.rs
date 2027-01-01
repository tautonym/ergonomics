#[derive(ergonomics::EnumCode)]
enum Code {
    #[code("ready")]
    Ready,
}
fn main() {
    println!("{}", Code::Ready);
}
