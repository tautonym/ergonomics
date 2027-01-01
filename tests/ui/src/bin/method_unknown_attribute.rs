struct Owner;

#[ergonomics::method]
#[rustfmt::skip]
fn read(_owner: &Owner) -> u8 {
    7
}

fn main() {}
