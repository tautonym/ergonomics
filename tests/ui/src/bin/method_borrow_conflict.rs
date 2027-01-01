struct Owner(Vec<u8>);

#[ergonomics::method]
fn bytes(owner: &mut Owner) -> &mut [u8] {
    owner.0.as_mut_slice()
}

fn main() {
    let mut owner = Owner(vec![1, 2]);
    let first = owner.bytes();
    let second = owner.bytes();
    first[0] = second[1];
}
