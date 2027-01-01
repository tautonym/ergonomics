struct Borrowed<'data>(&'data str);
type View<'data> = &'data str;

#[ergonomics::method]
fn into_value<'data>(owner: Borrowed<'data>) -> View<'_> {
    owner.0
}

fn main() {}
