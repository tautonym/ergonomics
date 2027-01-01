#[ergonomics::extension(pub CopyExt)]
impl u8 {
    fn copied(&self) -> impl Copy + use<> {
        *self
    }
}

fn main() {}
