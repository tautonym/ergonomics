#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
struct Key<'a>(&'a str);
fn main() {
    let key;
    {
        let text = String::from("temporary");
        key = Key(text.as_str());
    }
    let mut state = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(&key, &mut state);
}
