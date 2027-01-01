#[ergonomics::extension(pub ValuesExt)]
impl Vec<u8> {
    fn first_mutable(&mut self) -> &mut u8 {
        &mut self[0]
    }
}

fn main() {
    let mut values = vec![7];
    let first = values.first_mutable();
    let second = values.first_mutable();
    *first += *second;
}
