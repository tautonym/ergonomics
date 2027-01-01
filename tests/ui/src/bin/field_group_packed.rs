#[repr(C, packed)]
#[derive(ergonomics::FieldGroup)]
#[group(name = items, item = &u32)]
struct Value {
    #[group(items)]
    value: u32,
}

fn main() {}
