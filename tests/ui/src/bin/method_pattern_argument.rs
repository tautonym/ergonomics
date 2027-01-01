struct Owner;

#[ergonomics::method]
fn add(_owner: &Owner, (left, right): (u8, u8)) -> u8 {
    left + right
}

fn main() {}
