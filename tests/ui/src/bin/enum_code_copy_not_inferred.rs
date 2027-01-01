#[derive(ergonomics::EnumCode)]
enum Code {
    #[code("ready")]
    Ready,
}
fn require_copy<T: Copy>() {}
fn main() {
    require_copy::<Code>();
}
