struct Owner;

#[ergonomics::method]
fn values(_owner: &Owner) -> impl Iterator<Item = u8> {
    [7].into_iter()
}

fn selected(owner: &Owner, direct: bool) -> impl Iterator<Item = u8> + '_ {
    if direct {
        values(owner)
    } else {
        owner.values()
    }
}

fn main() {
    let _ = selected(&Owner, true).count();
}
