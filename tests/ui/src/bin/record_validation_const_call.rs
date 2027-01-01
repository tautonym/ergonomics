#[derive(ergonomics::Validate)]
#[validate(error = (), check(check))]
struct Record;
fn check(_: &Record) -> Result<(), ()> {
    Ok(())
}
const CHECKED: Result<(), ()> = Record.validate();
fn main() {
    let _ = CHECKED;
}
