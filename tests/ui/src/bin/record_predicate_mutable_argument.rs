fn check(_: &mut u8) -> bool {
    true
}

#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(#[validate(predicate = check, error = ())] u8);

fn main() {}
