mod owner {
    #[derive(ergonomics::With)]
    struct Config {
        #[with(validate = check, error = ())]
        value: u8,
    }
    fn check(_: &u8) -> Result<(), ()> {
        Ok(())
    }
    pub fn new() -> Config {
        Config { value: 1 }
    }
}
fn main() {
    let _ = owner::new().with_value(2);
}
