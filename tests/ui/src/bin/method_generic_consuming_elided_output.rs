struct Borrowed<'data>(&'data str);

#[ergonomics::method]
fn into_value<'data>(owner: Borrowed<'data>) -> &str {
    owner.0
}

fn main() {}
