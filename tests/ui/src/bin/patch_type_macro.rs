macro_rules! payload_type {
    () => {
        u8
    };
}
#[derive(ergonomics::Patch)]
struct Model {
    #[patch]
    value: payload_type!(),
}
fn main() {}
