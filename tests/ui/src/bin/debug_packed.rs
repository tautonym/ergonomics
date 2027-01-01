#[derive(ergonomics::Debug)]
#[repr(packed)]
struct Value {
    #[debug(redact)]
    hidden: u32,
}
fn main() {}
