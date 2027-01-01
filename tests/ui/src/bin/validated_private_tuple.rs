mod domain {
    #[derive(ergonomics::Validated)]
    #[validated(validate(check), error = ())]
    pub struct Checked(u8);
    fn check(_: &u8) -> Result<(), ()> {
        Ok(())
    }
}
fn main() {
    let _value = domain::Checked(0);
}
