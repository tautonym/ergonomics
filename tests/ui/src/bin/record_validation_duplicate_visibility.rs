#[derive(ergonomics::Validate)]
#[validate(error = (), check(check), vis = pub, vis = pub(crate))]
struct Record;

fn main() {}
