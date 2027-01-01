mod inner {
    #[derive(ergonomics::FieldGroup)]
    #[group(name = items, item = &u8, vis = pub(self))]
    pub struct Value {
        #[group(items)]
        pub value: u8,
    }
}

fn main() {
    let value = inner::Value { value: 1 };
    let _ = value.items();
}
