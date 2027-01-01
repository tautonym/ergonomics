struct Owner;

#[ergonomics::delegate(to = self)]
impl Owner {
    fn run(&self);
}

fn main() {}
