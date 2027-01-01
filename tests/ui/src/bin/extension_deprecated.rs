#![deny(deprecated)]

#[ergonomics::extension(pub StringExt)]
impl String {
    #[deprecated(note = "use the replacement view")]
    fn legacy(&self) -> usize {
        self.len()
    }
}

fn main() {
    let _ = String::from("legacy").legacy();
}
