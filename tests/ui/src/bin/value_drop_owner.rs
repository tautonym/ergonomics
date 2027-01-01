#[derive(ergonomics::Value)]
#[value(into_inner)]
struct Owner(String);
impl Drop for Owner {
    fn drop(&mut self) {}
}
fn main() {}
