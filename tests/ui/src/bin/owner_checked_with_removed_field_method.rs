#[derive(ergonomics::With)]
struct Config {
    #[cfg(any())]
    #[with(validate_with_owner = Missing::callback, error = MissingError)]
    removed: MissingType,
    value: u8,
}
fn main() {
    let _ = Config { value: 1 }.with_removed(2);
}
