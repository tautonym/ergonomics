#[derive(ergonomics::FieldGroup)]
#[group(name = items, item = &u8)]
struct Value {
    #[group(items, items)]
    value: u8,
}

fn main() {}
