#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
struct Key<'a>(&'a str);
fn main() {
    let mut sorted = std::collections::BTreeSet::new();
    {
        let text = String::from("temporary");
        sorted.insert(Key(&text));
    }
    let _ = sorted.len();
}
