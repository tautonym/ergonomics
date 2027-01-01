struct Owner<T>(T);

#[ergonomics::method]
fn tagged<T, U>(owner: Owner<T>, value: U) -> (T, U) {
    (owner.0, value)
}

fn main() {
    let _ = Owner(1_u8).tagged::<u8, u16>(2_u8);
}
