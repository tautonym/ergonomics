#[derive(ergonomics::Access)]
struct Owner(#[into(name = into_inner)] String);
impl Drop for Owner {
    fn drop(&mut self) {}
}
fn main() {}
