fn check(_: String) -> bool {
    true
}

#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(#[validate(predicate = check, error = ())] String);

fn main() {}
