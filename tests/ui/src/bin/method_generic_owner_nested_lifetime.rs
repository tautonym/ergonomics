struct Owner<T>(T);

#[ergonomics::method]
fn len<'data>(owner: &Owner<&'data str>) -> usize {
    owner.0.len()
}

fn main() {}
