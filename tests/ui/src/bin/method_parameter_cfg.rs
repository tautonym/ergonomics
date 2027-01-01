struct Owner;

#[ergonomics::method]
fn read(_owner: &Owner, #[cfg(any())] _removed: u8) -> u8 {
    7
}

fn main() {}
