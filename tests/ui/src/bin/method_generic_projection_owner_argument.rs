struct Owner<T>(T);

trait Source {
    type Item;
}

#[ergonomics::method]
fn read<T: Source>(owner: &Owner<T::Item>) -> &T::Item {
    &owner.0
}

fn main() {}
