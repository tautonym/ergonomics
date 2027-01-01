#[ergonomics::builder]
fn run(value: impl std::fmt::Debug + Send) -> String {
    format!("{value:?}")
}
fn main() {
    let _ = run_builder().value(std::rc::Rc::new(7_i32));
}
