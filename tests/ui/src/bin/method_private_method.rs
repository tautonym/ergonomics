mod owner {
    pub struct Owner;

    #[ergonomics::method]
    fn read(_owner: &Owner) -> u8 {
        7
    }
}

fn main() {
    let _ = owner::Owner.read();
}
