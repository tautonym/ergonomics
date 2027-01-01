#[derive(ergonomics::Display)]
#[display("{value}")]
struct Record<T> {
    value: T,
}
struct NoDisplay;
fn require_display<T: core::fmt::Display>(_: &T) {}
fn main() {
    require_display(&Record { value: NoDisplay });
}
