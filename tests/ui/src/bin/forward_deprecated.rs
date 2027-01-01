#![deny(deprecated)]

struct Inner {
    value: u8,
}
struct Owner {
    inner: Inner,
}

#[ergonomics::forward(fields = inner, copy)]
impl Owner {
    #[deprecated(note = "use the replacement view")]
    fn value(&self) -> u8;
}

fn main() {
    let owner = Owner {
        inner: Inner { value: 7 },
    };
    let _ = owner.value();
}
