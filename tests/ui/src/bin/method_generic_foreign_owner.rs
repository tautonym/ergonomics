#[ergonomics::method]
fn count<T>(owner: &Vec<T>) -> usize {
    owner.len()
}

fn main() {}
