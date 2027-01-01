macro_rules! width {
    () => {
        3
    };
}

struct Owner<const N: usize>([u8; N]);

#[ergonomics::method]
fn len(owner: &Owner<{ width!() }>) -> usize {
    owner.0.len()
}

fn main() {}
