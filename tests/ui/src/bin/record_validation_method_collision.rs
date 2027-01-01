#[derive(ergonomics::Validate)]
#[validate(error = (), check(check))]
struct Record;
fn check(_: &Record) -> Result<(), ()> {
    Ok(())
}
impl Record {
    fn validate(&self) -> Result<(), ()> {
        Ok(())
    }
}

fn main() {}
