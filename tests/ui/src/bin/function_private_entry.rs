mod internal {
    #[ergonomics::builder]
    fn read(value: u8) -> u8 {
        value
    }
}

fn main() {
    let _ = internal::read_builder().value(1).call();
}
