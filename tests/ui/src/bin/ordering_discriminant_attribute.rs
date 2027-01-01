#[derive(PartialEq, Eq, ergonomics::PartialOrd, ergonomics::Ord)]
enum Code {
    First = {
        #[allow(dead_code)]
        const VALUE: isize = -10;
        VALUE
    },
    Next,
}
fn main() {}
