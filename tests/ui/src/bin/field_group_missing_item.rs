#[derive(ergonomics::FieldGroup)]
#[group(name = items)]
struct Value {
    #[group(items)]
    value: u8,
}

fn main() {}
