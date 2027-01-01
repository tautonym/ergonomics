#![deny(unused_must_use)]

struct Inner {
    value: u8,
}
struct Owner {
    inner: Inner,
}

#[ergonomics::forward(fields = inner, copy)]
impl Owner {
    #[must_use]
    fn value(&self) -> u8;
}

fn main() {
    let owner = Owner {
        inner: Inner { value: 7 },
    };
    owner.value();
}
