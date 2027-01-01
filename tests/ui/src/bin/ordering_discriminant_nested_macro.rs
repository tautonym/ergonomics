macro_rules! tag {
    () => {
        10
    };
}
#[derive(PartialEq, Eq, ergonomics::PartialOrd, ergonomics::Ord)]
enum Code {
    First = { 1 + tag!() },
    Next,
}
fn main() {}
