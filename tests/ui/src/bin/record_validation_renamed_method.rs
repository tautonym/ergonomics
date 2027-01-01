#[derive(ergonomics::Validate)]
#[validate(error = (), check(check), name = inspect)]
struct Record;
fn check(_: &Record) -> Result<(), ()> {
    Ok(())
}
fn main() {
    let _ = Record.validate();
}
