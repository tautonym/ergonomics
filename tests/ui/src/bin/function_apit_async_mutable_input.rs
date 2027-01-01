#[ergonomics::builder]
async fn run<'input>(target: &'input mut usize, change: impl FnOnce() -> usize) {
    std::future::pending::<()>().await;
    *target = change();
}
fn main() {
    let mut value = 0;
    let future = run_builder().target(&mut value).change(|| 7).call();
    value = 9;
    drop(future);
    println!("{value}");
}
