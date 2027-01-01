mod other {}
#[derive(ergonomics::Validate)]
#[validate(error = (), check(check), vis = pub(in crate::other))]
pub struct Record;
fn check(_: &Record) -> Result<(), ()> {
    Ok(())
}

fn main() {}
