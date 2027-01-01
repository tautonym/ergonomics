macro_rules! number_type {
    () => {
        u8
    };
}
#[derive(PartialEq, Eq, ergonomics::PartialOrd, ergonomics::Ord)]
enum Code {
    First = {
        let _: number_type!() = 0;
        -10
    },
    Next,
}
fn main() {}
