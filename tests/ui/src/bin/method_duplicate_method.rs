struct Owner;

impl Owner {
    fn read(&self) -> u8 {
        5
    }
}

#[ergonomics::method]
fn read(_owner: &Owner) -> u8 {
    7
}

fn main() {}
