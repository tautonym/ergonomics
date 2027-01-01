struct Owner<const N: usize>([u8; N]);

#[ergonomics::method]
fn len<const N: usize>(owner: &Owner<{ N + 1 }>) -> usize {
    owner.0.len()
}

fn main() {}
