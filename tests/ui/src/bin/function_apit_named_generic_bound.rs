struct NotClone;
#[ergonomics::builder]
fn run<T: Clone>(value: impl Into<T>) -> T {
    value.into()
}
fn main() {
    let _ = run_builder::<NotClone>().value(NotClone);
}
