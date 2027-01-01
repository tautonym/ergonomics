#[ergonomics::method]
fn bytes_len(owner: &String) -> usize {
    owner.len()
}

fn main() {}
