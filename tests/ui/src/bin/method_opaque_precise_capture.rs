struct Owner;

#[ergonomics::method]
fn copied(_owner: &Owner) -> impl Copy + use<> {
    7_u8
}

fn main() {}
