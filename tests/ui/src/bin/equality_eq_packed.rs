#[derive(ergonomics::Eq)]
#[repr(C, packed(2))]
struct Key(u16);
impl PartialEq for Key {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
fn main() {}
