struct Owner;

#[ergonomics::delegate(to = self)]
impl Owner {
    #[delegate(method = write, args(value), args(value))]
    fn run(&self, value: u8);
}

fn main() {}
