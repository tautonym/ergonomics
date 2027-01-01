struct Owner;

#[ergonomics::method(name = read, name = view)]
fn value(_owner: &Owner) -> u8 {
    7
}

fn main() {}
