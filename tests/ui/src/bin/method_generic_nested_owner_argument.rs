struct Owner<T>(T);

#[ergonomics::method]
fn len<T>(owner: &Owner<Vec<T>>) -> usize {
    owner.0.len()
}

fn main() {}
