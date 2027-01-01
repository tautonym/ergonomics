struct Owner;

#[ergonomics::method]
unsafe fn read(_owner: &Owner) -> u8 {
    7
}

fn main() {}
