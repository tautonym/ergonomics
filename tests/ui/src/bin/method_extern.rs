struct Owner;

#[ergonomics::method]
extern "C" fn read(_owner: &Owner) -> u8 {
    7
}

fn main() {}
