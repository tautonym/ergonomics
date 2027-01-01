mod private {
    pub struct Owner;

    #[ergonomics::method]
    async fn read(_owner: &Owner) -> u8 {
        7
    }
}

fn main() {
    let future = private::Owner.read();
    drop(future);
}
