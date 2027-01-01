#[derive(ergonomics::Default)]
struct Value(u8);
impl Default for Value {
    fn default() -> Self {
        Self(3)
    }
}
fn main() {}
