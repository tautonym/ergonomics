macro_rules! width {
    () => {
        3
    };
}

struct Owner<T>(T);

#[ergonomics::method]
fn read<T>(owner: &Owner<T>) -> &T
where
    [u8; width!()]: Sized,
{
    &owner.0
}

fn main() {}
