#![allow(invalid_type_param_default)]

struct Owner<T>(T);

#[ergonomics::method]
fn read<T = u8>(owner: &Owner<T>) -> &T {
    &owner.0
}

fn main() {}
