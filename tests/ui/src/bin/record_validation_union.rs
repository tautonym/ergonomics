#[derive(ergonomics::Validate)]
#[validate(error = (), check(check))]
union Record {
    value: u8,
}

fn main() {}
