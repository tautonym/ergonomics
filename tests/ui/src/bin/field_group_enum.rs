#[derive(ergonomics::FieldGroup)]
#[group(name = items, item = &u8)]
enum Value {
    Present(u8),
}

fn main() {}
