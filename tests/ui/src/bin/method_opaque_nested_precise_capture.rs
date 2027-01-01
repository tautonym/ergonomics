struct Owner;

#[ergonomics::method]
fn copied(_owner: &Owner) -> Option<impl Copy + use<>> {
    Some(7_u8)
}

fn main() {}
