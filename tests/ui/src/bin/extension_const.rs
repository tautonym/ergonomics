#[ergonomics::extension(pub StringExt)]
impl String {
    const fn observed(&self) -> usize {
        7
    }
}

fn main() {}
