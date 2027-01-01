struct Owner;

#[ergonomics::delegate(to = self)]
impl Owner {
    fn consume(&self, _first: String, _second: String) {}

    #[delegate(method = consume, args(value, value))]
    fn run(&self, value: String);
}

fn main() {}
