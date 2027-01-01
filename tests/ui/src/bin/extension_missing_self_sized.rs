#[ergonomics::extension(pub StringExt)]
impl String {
    fn retained(&self) -> Option<Self> {
        Some(self.clone())
    }
}

fn main() {}
