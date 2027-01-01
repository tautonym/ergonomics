#[derive(ergonomics::Validated)]
#[validated]
struct Checked(u8);
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}
