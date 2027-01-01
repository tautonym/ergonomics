#[derive(ergonomics::Patch)]
#[patch(name = Changes, name = MoreChanges)]
struct Model {
    #[patch]
    value: u8,
}
fn main() {}
