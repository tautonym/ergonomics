struct Owner;

#[ergonomics::method]
fn values(_owner: &Owner) -> impl Iterator<Item = u8> {
    [2_u8, 3].into_iter()
}

fn main() {
    let _ = Owner.values().next_back();
}
