struct Owner;

#[ergonomics::method(rename = read)]
fn value(_owner: &Owner) -> u8 {
    7
}

fn main() {}
