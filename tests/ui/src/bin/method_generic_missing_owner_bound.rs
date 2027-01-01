struct NoClone;
struct Owner<T>(T);

#[ergonomics::method]
fn cloned<T: Clone>(owner: &Owner<T>) -> T {
    owner.0.clone()
}

fn main() {
    let _ = Owner(NoClone).cloned();
}
