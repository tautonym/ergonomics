struct Expected;
struct Provided;

impl From<Provided> for Expected {
    fn from(_: Provided) -> Self {
        Self
    }
}

#[derive(ergonomics::Validate)]
#[validate(error = Expected)]
struct Record(#[validate(predicate = |_| false, error = Provided)] u8);

fn main() {}
