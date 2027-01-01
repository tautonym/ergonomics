macro_rules! output {
    () => {
        usize
    };
}

#[ergonomics::extension(pub StringExt)]
impl String {
    fn observed(&self) -> output!() {
        self.len()
    }
}

fn main() {}
