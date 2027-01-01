#[derive(ergonomics::Patch)]
#[patch(name = Changes)]
#[patch(name = MoreChanges)]
struct Model {
    #[patch]
    value: u8,
}
fn main() {}
