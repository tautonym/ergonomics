type Maybe<T> = Option<T>;
#[derive(ergonomics::Access)]
struct Record {
    #[get(option_ref)]
    value: Maybe<u8>,
}
fn main() {}
