#[derive(ergonomics::FieldGroup)]
#[group(name = items, item = &'static u8)]
struct Value {
    #[group(items)]
    value: u8,
}

fn main() {}
