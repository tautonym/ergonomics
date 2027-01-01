#![deny(unused_must_use)]

#[ergonomics::extension(pub StringExt)]
impl String {
    #[must_use = "inspect the observed value"]
    fn observed(&self) -> usize {
        self.len()
    }
}

fn main() {
    String::from("observed").observed();
}
