trait Metric {}

#[derive(ergonomics::FieldGroup)]
#[group(name = items, item = &dyn Metric)]
struct Value<T> {
    #[group(items)]
    value: T,
}

fn main() {}
