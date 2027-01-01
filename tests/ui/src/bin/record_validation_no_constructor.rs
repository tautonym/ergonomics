#[derive(ergonomics::Validate)]
#[validate(error = (), check(check))]
struct Record(u8);
fn check(_: &Record) -> Result<(), ()> {
    Ok(())
}
fn main() {
    let _ = Record::new(1);
}
