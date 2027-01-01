#[derive(ergonomics::Value)]
#[value(from)]
struct Multiple(#[cfg(all())] u8, #[cfg(all())] u16);

fn main() {}
