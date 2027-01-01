mod model {
    pub struct Owner<T>(pub T);

    #[ergonomics::method]
    fn value<T>(owner: &Owner<T>) -> &T {
        &owner.0
    }
}

fn main() {
    let _ = model::Owner(1_u8).value();
}
