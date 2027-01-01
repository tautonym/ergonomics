struct Owner;

#[ergonomics::method]
#[track_caller]
async fn read(_owner: &Owner) -> u8 {
    7
}

fn main() {}
