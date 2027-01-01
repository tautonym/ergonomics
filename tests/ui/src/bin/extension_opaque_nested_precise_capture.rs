#[ergonomics::extension(pub CopyExt)]
impl u8 {
    fn copied(&self) -> Option<impl Copy + use<Self>> {
        Some(*self)
    }
}

fn main() {}
