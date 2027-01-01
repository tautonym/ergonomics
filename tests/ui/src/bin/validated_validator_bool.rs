#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
struct Checked(u8);
fn check(_: &u8) -> bool {
    true
}

fn main() {}
