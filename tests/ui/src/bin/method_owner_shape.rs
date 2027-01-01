#[ergonomics::method]
fn read(owner: &[u8; 3]) -> u8 {
    owner[0]
}

fn main() {}
