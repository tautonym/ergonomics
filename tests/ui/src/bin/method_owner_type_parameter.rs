#[ergonomics::method]
fn read<T>(owner: &T) -> &T {
    owner
}

fn main() {}
