struct Owner<T>(T);

#[ergonomics::method]
fn byte_count(owner: &Owner<Vec<u8>>) -> usize {
    owner.0.len()
}

fn main() {
    let _ = Owner(String::from("other specialization")).byte_count();
}
