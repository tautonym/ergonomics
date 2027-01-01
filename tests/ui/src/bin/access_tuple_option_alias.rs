type Maybe<T> = Option<T>;
#[derive(ergonomics::Access)]
struct Record(#[get(name = inner, option_ref)] Maybe<String>);
fn main() {}
