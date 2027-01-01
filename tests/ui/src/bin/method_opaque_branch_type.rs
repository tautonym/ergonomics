struct Owner;

#[ergonomics::method]
fn values(_owner: &Owner, first: bool) -> impl Iterator<Item = u8> {
    if first {
        std::iter::once(7_u8)
    } else {
        [2_u8, 3].into_iter()
    }
}

fn main() {}
