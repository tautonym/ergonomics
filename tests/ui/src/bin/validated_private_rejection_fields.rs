mod domain {
    #[derive(ergonomics::Validated)]
    #[validated(validate(check), error = ())]
    pub struct Checked(u8);
    fn check(_: &u8) -> Result<(), ()> {
        Ok(())
    }
}
fn main() {
    let rejection = domain::Checked::new(0).err().unwrap();
    let _value = rejection.value;
}
