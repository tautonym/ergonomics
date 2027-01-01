struct Reader;

impl Reader {
    #[ergonomics::builder]
    fn read(&self) -> u8 {
        1
    }
}

fn main() {}
