#[derive(ergonomics::Validate)]
#[validate(error = (), check(check))]
enum Record {
    Entry,
}

fn main() {}
