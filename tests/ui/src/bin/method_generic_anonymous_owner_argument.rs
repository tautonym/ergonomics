struct Owner<T>(T);

#[ergonomics::method]
fn touch(_owner: &Owner<impl Clone>) {}

fn main() {}
