#[ergonomics::builder]
fn run(change: impl FnOnce()) {
    change();
}
fn main() {
    let mut text = String::new();
    let builder = run_builder().change(|| text.push('a'));
    text.push('b');
    builder.call();
}
