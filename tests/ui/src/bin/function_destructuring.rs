#[ergonomics::builder]
fn add((left, right): (u8, u8)) -> u8 {
    left + right
}

fn main() {}
