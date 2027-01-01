struct Owner<T>(T);

#[ergonomics::method]
fn into_value<T>(owner: Owner<T>) -> T {
    owner.0
}

fn main() {
    let owner = Owner(String::from("moved"));
    let _ = owner.into_value();
    let _ = owner.into_value();
}
