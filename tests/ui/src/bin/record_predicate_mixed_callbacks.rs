#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(#[validate(check, predicate = |_| true, error = ())] u8);

fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}
