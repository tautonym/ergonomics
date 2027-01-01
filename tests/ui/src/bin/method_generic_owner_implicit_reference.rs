struct Owner<T>(T);

#[ergonomics::method]
fn len(owner: &Owner<&str>) -> usize {
    owner.0.len()
}

fn main() {}
