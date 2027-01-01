struct Owner;

#[ergonomics::method]
#[expect(dead_code)]
fn read(_owner: &Owner) -> u8 {
    7
}

fn main() {}
