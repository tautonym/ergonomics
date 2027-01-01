struct Owner;

#[ergonomics::delegate(to = self)]
impl Owner {
    fn write(&self, _value: u8) {}

    #[delegate(method = write, args(value))]
    fn run(&self, value: String);
}

fn main() {}
