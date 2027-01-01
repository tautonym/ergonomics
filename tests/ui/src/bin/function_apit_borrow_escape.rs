#[ergonomics::builder]
fn run<'input>(values: impl Iterator<Item = &'input str>) -> Vec<&'input str> {
    values.collect()
}
fn main() {
    let values = {
        let text = String::from("events");
        run_builder().values(std::iter::once(text.as_str())).call()
    };
    println!("{values:?}");
}
