struct Borrowed<'data>(&'data str);

#[ergonomics::method]
fn len(owner: &Borrowed<'_>) -> usize {
    owner.0.len()
}

fn main() {}
