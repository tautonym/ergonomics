struct Truth;

impl core::ops::Not for Truth {
    type Output = bool;
    fn not(self) -> bool {
        false
    }
}

fn check(_: &u8) -> Truth {
    Truth
}

#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(#[validate(predicate = check, error = ())] u8);

fn main() {}
