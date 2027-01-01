#[ergonomics::builder]
fn run(value: impl std::fmt::Debug) -> String {
    format!("{value:?}")
}
fn require_send<T: Send>(_: T) {}
fn main() {
    require_send(run_builder().value(std::rc::Rc::new(7_i32)));
}
