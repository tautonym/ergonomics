#[derive(ergonomics::Access)]
struct Wrapper<T: ?Sized>(#[into(name = into_inner)] T);
fn extract(value: Box<Wrapper<str>>) {
    let _ = value.into_inner();
}
fn main() {}
