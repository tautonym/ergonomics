#![deny(unused_must_use)]

struct Owner;

#[ergonomics::method]
#[must_use = "inspect the observed value"]
fn read(_owner: &Owner) -> u8 {
    7
}

fn main() {
    Owner.read();
}
