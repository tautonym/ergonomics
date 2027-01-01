struct Owner;

#[ergonomics::forward(fields = inner(), copy)]
impl Owner {
    fn value(&self) -> u8;
}

fn main() {}
