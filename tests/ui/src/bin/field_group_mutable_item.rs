#[derive(ergonomics::FieldGroup)]
#[group(name = items, item = &mut u8)]
struct Value {
    #[group(items)]
    value: u8,
}

fn main() {}
