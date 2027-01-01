struct Owner(String);

#[ergonomics::method]
fn finish(owner: Owner) -> String {
    owner.0
}

fn main() {
    let owner = Owner("move only".into());
    let _ = owner.finish();
    let _ = owner.finish();
}
