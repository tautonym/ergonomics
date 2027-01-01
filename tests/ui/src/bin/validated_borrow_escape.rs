#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
struct Checked<'a>(&'a str);
fn check(_: &&str) -> Result<(), ()> {
    Ok(())
}
fn main() {
    let value;
    {
        let local = String::from("temporary");
        value = Checked::new(&local).unwrap();
    }
    let _still_live = value;
}
