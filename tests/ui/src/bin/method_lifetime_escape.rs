struct Owner(String);

#[ergonomics::method]
fn read(owner: &Owner) -> &str {
    &owner.0
}

fn leak() -> &'static str {
    let owner = Owner("temporary".into());
    owner.read()
}

fn main() {
    let _ = leak();
}
