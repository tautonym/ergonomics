#[derive(ergonomics::Validated)]
#[validated(validate(check), error = &'static str)]
struct Empty(#[cfg(any())] u8);

fn check(_: &u8) -> Result<(), &'static str> {
    Ok(())
}

fn main() {}
