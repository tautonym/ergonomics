#[ergonomics::builder]
async fn run(value: impl AsRef<str>) -> usize {
    value.as_ref().len()
}
fn main() {
    let future = {
        let text = String::from("events");
        run_builder().value(text.as_str()).call()
    };
    drop(future);
}
