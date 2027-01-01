#[derive(ergonomics::FieldGroup)]
#[group(name = items, item = &u8, count = items)]
struct Value {
    #[group(items)]
    value: u8,
}

fn main() {}
