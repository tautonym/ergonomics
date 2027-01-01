struct Owner;
trait Original {
    fn observed(&self) -> u8;
}

#[ergonomics::extension(pub Extra)]
impl Original for Owner {
    fn observed(&self) -> u8 {
        7
    }
}

fn main() {}
