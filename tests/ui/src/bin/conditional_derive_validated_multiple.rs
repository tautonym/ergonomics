#[derive(ergonomics::Validated)]
#[validated(validate(check), error = &'static str)]
struct Multiple(#[cfg(all())] u8, #[cfg(all())] u16);

fn check(_: &u8) -> Result<(), &'static str> {
    Ok(())
}

fn main() {}
