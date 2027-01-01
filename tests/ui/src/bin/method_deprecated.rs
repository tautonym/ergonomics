#![deny(deprecated)]

struct Owner;

#[ergonomics::method]
#[deprecated(note = "use the replacement view")]
fn read(_owner: &Owner) -> u8 {
    7
}

fn main() {
    let _ = Owner.read();
}
