struct Owner;
struct Token;

#[ergonomics::method]
fn duplicate<T: Clone>(_owner: &Owner, value: &T) -> T {
    value.clone()
}

fn main() {
    let _ = Owner.duplicate(&Token);
}
