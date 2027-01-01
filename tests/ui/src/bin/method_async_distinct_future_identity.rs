struct Owner;

#[ergonomics::method]
async fn read(_owner: &Owner) -> u8 {
    7
}

fn main() {
    let owner = Owner;
    let mut future = read(&owner);
    future = owner.read();
    drop(future);
}
