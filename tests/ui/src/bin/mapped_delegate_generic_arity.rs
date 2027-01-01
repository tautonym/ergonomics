struct Owner;

#[ergonomics::delegate(to = self)]
impl Owner {
    fn write(&self, _value: u8) {}

    #[delegate(method = write, args(value))]
    fn run<T>(&self, value: u8);
}

fn main() {}
