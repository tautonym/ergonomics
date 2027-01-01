#[derive(ergonomics::Eq)]
union Key {
    value: u8,
}
impl PartialEq for Key {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
fn main() {}
