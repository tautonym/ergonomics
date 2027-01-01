mod domain {
    #[derive(ergonomics::Validate)]
    #[validate(error = (), check(check), vis = pub(self))]
    pub struct Record;
    fn check(_: &Record) -> Result<(), ()> {
        Ok(())
    }
}
fn main() {
    let _ = domain::Record.validate();
}
