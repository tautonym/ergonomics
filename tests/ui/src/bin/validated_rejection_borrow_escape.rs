#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
struct Checked<'a>(&'a str);
fn check(_: &&str) -> Result<(), ()> {
    Err(())
}
fn main() {
    let rejection;
    {
        let local = String::from("temporary");
        rejection = Checked::new(&local).err().unwrap();
    }
    let _still_live = rejection.into_parts();
}
