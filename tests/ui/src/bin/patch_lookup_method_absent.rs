#[derive(ergonomics::Patch)]
struct Config {
    #[patch]
    value: u8,
}
fn main() {
    let _ = ConfigPatch::try_from_lookup(|_| Ok::<Option<&str>, u8>(Some("1")));
}
