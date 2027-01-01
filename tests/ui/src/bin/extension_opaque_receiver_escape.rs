#[ergonomics::extension(pub SnapshotExt)]
impl u8 {
    fn values(&self) -> impl Iterator<Item = u8> {
        [7].into_iter()
    }
}

fn main() {
    let values = {
        let number = 7_u8;
        number.values()
    };
    let _ = values.count();
}
