struct NoClone;
struct Owner<T>(T);

#[ergonomics::method]
fn copy_input<T, U: Clone>(_owner: &Owner<T>, value: U) -> U {
    value.clone()
}

fn main() {
    let _ = Owner(1_u8).copy_input(NoClone);
}
