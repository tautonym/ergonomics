use ergonomics_reference::error_boundary::InvalidInput;
fn require_error<T: std::error::Error>(_: T) {}
fn main() {
    require_error(InvalidInput::Limit("0"));
}
