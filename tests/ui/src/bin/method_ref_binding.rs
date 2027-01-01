struct Owner;

#[ergonomics::method]
fn read(ref owner: Owner) -> usize {
    std::mem::size_of_val(owner)
}

fn main() {}
