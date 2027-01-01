struct Owner<T>(T);

#[ergonomics::method]
fn value_mut<T>(owner: &mut Owner<T>) -> &mut T {
    &mut owner.0
}

fn main() {
    let mut owner = Owner(1_u8);
    let first = owner.value_mut();
    let second = owner.value_mut();
    *first += *second;
}
