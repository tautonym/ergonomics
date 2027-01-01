#[derive(ergonomics::FieldGroup)]
#[group(name = items, item = &u8)]
struct Value {
    #[group(missing)]
    value: u8,
}

fn main() {}
