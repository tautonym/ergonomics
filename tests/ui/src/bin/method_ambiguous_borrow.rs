struct Owner(String);

#[ergonomics::method]
fn read(owner: &Owner, _key: &str) -> &str {
    &owner.0
}

fn main() {}
