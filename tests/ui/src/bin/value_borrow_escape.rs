#[derive(ergonomics::Value)]
#[value(as_ref)]
struct Value(String);
fn main() {
    let borrowed: &String;
    {
        let value = Value(String::from("temporary"));
        borrowed = value.as_ref();
    }
    println!("{borrowed}");
}
