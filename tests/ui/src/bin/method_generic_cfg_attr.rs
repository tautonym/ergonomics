struct Owner;

#[ergonomics::method]
fn read<#[cfg_attr(all(), allow(dead_code))] T>(_owner: &Owner, _value: T) -> u8 {
    7
}

fn main() {}
